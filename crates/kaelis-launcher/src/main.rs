//! Kaelis entry point: claim the OS mutex before creating a runtime, parse a
//! small CLI surface, then run the desktop app or the requested operation.

use kaelis_api::accounts::{
    AccountKind, active_account, load_settings, migrated_accounts, switch_account,
};
use kaelis_api::auth::offline_profile;
use kaelis_api::launch::{LaunchIdentity, run_instance};
use kaelis_core::{
    ephemeral_log::EphemeralLog,
    handoff::{self, HandoffServer},
    instance::{DuplicateOptions, Instance},
    single_instance::{SingleInstance, SingleInstanceError},
};
use std::process::ExitCode;

#[derive(Debug)]
enum Action {
    Gui {
        /// A sign-in launch: create the window hidden, tray icon only.
        hidden: bool,
        /// An in-place update started this build while the build it replaced
        /// was still exiting. That process owns the single-instance guard, so
        /// this one waits for it before claiming anything.
        replace_pid: Option<u32>,
    },
    Help,
    Version {
        json: bool,
    },
    ListVersions {
        show_alpha: bool,
        show_beta: bool,
        show_snapshots: bool,
        json: bool,
    },
    Offline {
        name: String,
        json: bool,
    },
    Play {
        instance_id: String,
        /// Explicit offline name; otherwise the saved active offline account is
        /// used, so the CLI and the GUI launch as the same identity.
        username: Option<String>,
    },
    InstallMod {
        instance_id: String,
        spec: String,
    },
    Repair {
        instance_id: String,
    },
    ImportPack {
        instance_id: String,
        pack_path: String,
    },
    ExportInstance {
        instance_id: String,
        destination: String,
    },
    ImportInstance {
        archive: String,
    },
    /// Copy one instance into a new one, optionally with its world saves.
    Duplicate {
        instance_id: String,
        saves: bool,
        json: bool,
    },
    /// Machine-readable inventory for scripts, MCP servers, and CI.
    ListInstances {
        json: bool,
    },
    /// Machine-readable environment report.
    Status {
        json: bool,
    },
    /// Erase disposable files from every instance and prune the shared store.
    Clean {
        json: bool,
    },
    /// Every saved identity, with the one the next launch will use.
    Accounts {
        json: bool,
    },
    /// Read or change the per-user sign-in entry (Windows).
    Startup {
        enabled: bool,
        json: bool,
    },
    /// Choose the saved identity the next launch uses.
    UseAccount {
        name: String,
        json: bool,
    },
    /// Compare installed mods with the newest compatible Modrinth versions.
    CheckUpdates {
        instance_id: String,
        json: bool,
    },
    /// Download and install every available mod update.
    UpdateMods {
        instance_id: String,
        json: bool,
    },
}

fn main() -> ExitCode {
    let action = match parse_args(std::env::args().skip(1)) {
        Ok(action) => action,
        Err(error) => {
            eprintln!("[Kaelis] {error}\n\n{}", usage());
            return ExitCode::from(2);
        }
    };
    // A double-clicked GUI binary gets its own console window; hide it before
    // the first expensive step so it never flashes over the desktop.
    if matches!(&action, Action::Gui { .. }) {
        hide_own_console();
    }
    // An update in place starts the new build while the old one is still
    // exiting, and the old one still owns the single-instance guard and the
    // handoff endpoint. Waiting on its process handle costs nothing when it is
    // already gone, and it is a real wait inside Windows rather than a poll, so
    // the window appears the moment that process ends.
    if let Action::Gui {
        replace_pid: Some(pid),
        ..
    } = &action
    {
        wait_for_exit(*pid);
    }
    // Screenshot mode is a development-only visual check. It must be able to
    // run beside an installed launcher without claiming the global mutex or
    // handoff endpoint, and it closes itself after one captured frame.
    let screenshot_mode = std::env::var_os("KAELIS_SCREENSHOT").is_some();
    // Headless commands (help, offline profile, version list, mod install) are
    // safe to run beside an open launcher. Only GUI and game launches use the
    // single-instance guard and forward into the primary window.
    let interactive = matches!(&action, Action::Gui { .. } | Action::Play { .. });
    let _single_instance = if interactive && !screenshot_mode {
        match SingleInstance::claim() {
            Ok(guard) => Some(guard),
            // The primary binds its channel moments after this guard exists, so
            // the forwarder retries for long enough to cover a cold start.
            Err(SingleInstanceError::AlreadyRunning(_)) => {
                // A sign-in launch when Kaelis is already open is a no-op; it
                // must never pull the window in front of the user at login.
                if matches!(&action, Action::Gui { hidden: true, .. }) {
                    return ExitCode::SUCCESS;
                }
                return forward_to_primary();
            }
            Err(error) => {
                eprintln!("[Kaelis] could not claim single-instance guard: {error}");
                return ExitCode::FAILURE;
            }
        }
    } else {
        None
    };
    // The primary process hosts one bounded local channel so a second launch
    // can hand its arguments over instead of silently exiting.
    let handoff = if matches!(&action, Action::Gui { .. }) && !screenshot_mode {
        match HandoffServer::bind() {
            Ok(server) => Some(server),
            Err(error) => {
                // AddrInUse means another primary still owns the endpoint,
                // which needs no message of its own.
                if !matches!(&error, handoff::HandoffError::Io(io) if io.kind() == std::io::ErrorKind::AddrInUse)
                {
                    eprintln!("[Kaelis] single-instance handoff unavailable: {error}");
                }
                None
            }
        }
    } else {
        None
    };

    match action {
        Action::Help => {
            println!("{}", usage());
            ExitCode::SUCCESS
        }
        Action::Version { json } => {
            if json {
                print_json(serde_json::json!({
                    "name": kaelis_core::brand::LAUNCHER_NAME,
                    "version": env!("CARGO_PKG_VERSION"),
                    "platform": kaelis_core::brand::build_platform(),
                    "profile": if cfg!(debug_assertions) { "debug" } else { "release" },
                    "website": kaelis_core::brand::WEBSITE,
                    "checksums": kaelis_core::brand::CHECKSUMS_URL,
                }));
                return ExitCode::SUCCESS;
            }
            println!("{}", kaelis_core::brand::build_identity());
            println!("site: {}", kaelis_core::brand::WEBSITE);
            println!("checksums: {}", kaelis_core::brand::CHECKSUMS_URL);
            ExitCode::SUCCESS
        }
        Action::Offline { name, json } => {
            let profile = offline_profile(&name);
            let head = kaelis_api::auth::crafatar_head_url(&profile.uuid, 64);
            if json {
                print_json(serde_json::json!({
                    "name": profile.name,
                    "uuid": profile.uuid,
                    "head": head,
                }));
                return ExitCode::SUCCESS;
            }
            println!("offline profile: {} ({})", profile.name, profile.uuid);
            println!("head: {head}");
            ExitCode::SUCCESS
        }
        Action::ListInstances { json } => list_instances(json),
        Action::Status { json } => status(json),
        Action::Clean { json } => clean_junk(json),
        Action::Accounts { json } => list_accounts(json),
        Action::UseAccount { name, json } => use_account(&name, json),
        Action::Startup { enabled, json } => set_startup(enabled, json),
        Action::CheckUpdates { instance_id, json } => check_mod_updates(&instance_id, json, false),
        Action::UpdateMods { instance_id, json } => check_mod_updates(&instance_id, json, true),
        Action::ListVersions {
            show_alpha,
            show_beta,
            show_snapshots,
            json,
        } => list_versions(show_alpha, show_beta, show_snapshots, json),
        Action::Play {
            instance_id,
            username,
        } => play_instance(&instance_id, username.as_deref()),
        Action::InstallMod { instance_id, spec } => install_mod(&instance_id, &spec),
        Action::Repair { instance_id } => repair_instance(&instance_id),
        Action::ImportPack {
            instance_id,
            pack_path,
        } => import_pack(&instance_id, &pack_path),
        Action::ExportInstance {
            instance_id,
            destination,
        } => export_instance(&instance_id, &destination),
        Action::ImportInstance { archive } => import_instance(&archive),
        Action::Duplicate {
            instance_id,
            saves,
            json,
        } => duplicate_instance(&instance_id, saves, json),
        Action::Gui { hidden, .. } => run_gui(handoff, hidden),
    }
}

/// Drop the console Windows attaches to a GUI launch.
///
/// The process deliberately keeps the console subsystem so `--help`, `--play`
/// and the headless commands still print when run from a terminal. A GUI
/// launch, by contrast, detaches the console instead of hiding it: a hidden
/// console still exists, still belongs to this process, and can still be
/// restored in front of the launcher as a black window. Once detached there is
/// nothing left to restore.
///
/// Detaching is unconditional for a GUI launch, even when the console is shared
/// with a terminal: the terminal keeps its own window and its own commands,
/// while this process stops owning a console. `--help`, `--version`, and the
/// headless commands never reach this function.
#[cfg(windows)]
fn hide_own_console() {
    use windows_sys::Win32::System::Console::{FreeConsole, GetConsoleWindow};
    use windows_sys::Win32::UI::WindowsAndMessaging::{SW_HIDE, ShowWindow};

    // SAFETY: these calls read this process's own console and change its
    // attachment; the window handle is checked before it is used.
    unsafe {
        let window = GetConsoleWindow();
        if window.is_null() {
            return;
        }
        if FreeConsole() == 0 {
            // Detaching is the goal; a host that refuses it still gets no
            // console window in front of the launcher.
            ShowWindow(window, SW_HIDE);
        }
    }
}

#[cfg(not(windows))]
fn hide_own_console() {}

/// Wait for the build this one replaces to finish exiting.
///
/// The updater starts the replacement before its own process ends, and the
/// single-instance guard is only released at exit. Rather than polling for the
/// pid to disappear, this waits on the process handle itself: it returns the
/// instant the process ends, and after twenty seconds regardless, so a process
/// that refuses to die cannot keep the launcher off the screen forever.
#[cfg(windows)]
fn wait_for_exit(pid: u32) {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject,
    };

    // SAFETY: no pointers are involved. A pid that is already gone (or that
    // never existed) makes OpenProcess fail, which needs no handling because
    // there is then nothing to wait for.
    let handle = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, pid) };
    if handle.is_null() {
        return;
    }
    // SAFETY: `handle` is a synchronize-capable process handle, the timeout is
    // in milliseconds, and the handle is closed exactly once below.
    unsafe {
        WaitForSingleObject(handle, 20_000);
        CloseHandle(handle);
    }
}

#[cfg(not(windows))]
fn wait_for_exit(_pid: u32) {}

fn forward_to_primary() -> ExitCode {
    let arguments = std::env::args().skip(1).collect::<Vec<_>>();
    match handoff::forward(&arguments) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // The channel can be missing while a window still exists: an older
            // build, or a primary whose endpoint was never bound. Waking the
            // window natively keeps a double-click from being a silent no-op.
            if activate_existing_window() {
                return ExitCode::SUCCESS;
            }
            // Keep the exit code stable for scripts and say why the handoff
            // was lost; a launcher that opened nothing must not look happy.
            eprintln!("[Kaelis] another instance is running, but handoff failed: {error}");
            ExitCode::SUCCESS
        }
    }
}

/// Restore the window of the process that owns the single-instance guard.
///
/// This is the fallback for a lost handoff channel, not the normal path: the
/// window is found by the launcher title, so it works across processes.
#[cfg(windows)]
fn activate_existing_window() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SW_RESTORE, SW_SHOW, SetForegroundWindow, ShowWindow,
    };

    let title = wide(kaelis_core::brand::LAUNCHER_NAME);
    // SAFETY: both pointers are NUL-terminated and live for the call; a null
    // class name asks for any class with this exact title.
    let window = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
    if window.is_null() {
        return false;
    }
    // SAFETY: the handle was just returned for a live top-level window.
    unsafe {
        ShowWindow(window, SW_RESTORE);
        ShowWindow(window, SW_SHOW);
        SetForegroundWindow(window);
    }
    true
}

#[cfg(not(windows))]
fn activate_existing_window() -> bool {
    false
}

/// Erase disposable files from every instance, share what predates the store,
/// and prune cache entries no instance references.
fn set_startup(enabled: bool, json: bool) -> ExitCode {
    match kaelis_gui::set_launch_at_startup(enabled) {
        Ok(()) => {
            if json {
                print_json(serde_json::json!({ "startup": enabled }));
            } else {
                println!(
                    "Start with the system: {}.",
                    if enabled { "on" } else { "off" }
                );
            }
            ExitCode::SUCCESS
        }
        Err(error) => fail(error),
    }
}

fn clean_junk(json: bool) -> ExitCode {
    let instances = Instance::load_all().unwrap_or_default();
    let mut junk = kaelis_core::junk::JunkReport::default();
    for instance in &instances {
        if let Ok(report) = kaelis_core::junk::clean_instance(&instance.root) {
            junk.files += report.files;
            junk.dirs += report.dirs;
            junk.bytes += report.bytes;
        }
    }
    // Hashing an old instance is a one-time cost, so a run with nothing new to
    // share is instant.
    let mut shared = kaelis_api::content::ShareReport::default();
    for instance in &instances {
        shared.add(kaelis_api::content::seed_instance(&instance.root));
    }
    let pruned = kaelis_api::content::prune_unreferenced();
    // Only entries older than an hour: a running game's temp must survive.
    let swept = kaelis_core::sweeper::sweep_stale(3600).unwrap_or(0);
    if json {
        print_json(serde_json::json!({
            "instances": instances.len(),
            "junk": {
                "files": junk.files,
                "dirs": junk.dirs,
                "bytes": junk.bytes,
            },
            "shared": { "files": shared.files, "bytes": shared.bytes },
            "pruned": { "files": pruned.files, "bytes": pruned.bytes },
            "swept": swept,
        }));
        return ExitCode::SUCCESS;
    }
    println!("{}", junk.summary());
    if !shared.is_empty() {
        println!("{}", shared.summary());
    }
    if !pruned.is_empty() {
        println!(
            "Pruned unreferenced cache · {:.1} MiB",
            pruned.bytes as f64 / (1024.0 * 1024.0)
        );
    }
    if swept > 0 {
        println!("Swept {swept} stale temporary item(s).");
    }
    ExitCode::SUCCESS
}

fn parse_args(args: impl Iterator<Item = String>) -> Result<Action, String> {
    let mut args = args.peekable();
    let mut help = false;
    let mut version = false;
    let mut list_versions = false;
    let mut show_alpha = false;
    let mut show_beta = false;
    let mut show_snapshots = false;
    let mut hide_snapshots = false;
    let mut offline_name = None;
    let mut instance_id = None;
    let mut repair_instance_id = None;
    let mut install_mod = None;
    let mut import_pack = None;
    let mut export_instance = None;
    let mut import_instance = None;
    let mut duplicate_instance = None;
    let mut duplicate_with_worlds = false;
    let mut list_instances = false;
    let mut status = false;
    let mut clean = false;
    let mut tray_only = false;
    let mut replace_pid = None;
    let mut startup = None;
    let mut accounts_report = false;
    let mut use_account = None;
    let mut check_updates = None;
    let mut update_mods = None;
    let mut json = false;
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--help" | "-h" => help = true,
            "--version" | "-V" => version = true,
            "--list-versions" => list_versions = true,
            "--show-alpha" => show_alpha = true,
            "--show-beta" => show_beta = true,
            "--show-snapshots" => show_snapshots = true,
            "--hide-snapshots" => {
                show_snapshots = false;
                hide_snapshots = true;
            }
            "--list-instances" => list_instances = true,
            "--json" => json = true,
            "--status" => status = true,
            "--clean" => clean = true,
            // Used by the per-user sign-in entry. It is accepted on its own:
            // opening the launcher hidden is the whole request.
            "--tray" | "--minimized" => tray_only = true,
            // Written by the updater, never by hand: see `Action::Gui`.
            "--replace-pid" => {
                replace_pid = Some(
                    args.next()
                        .and_then(|value| value.parse::<u32>().ok())
                        .ok_or_else(|| "--replace-pid requires a process id".to_owned())?,
                );
            }
            "--accounts" => accounts_report = true,
            "--startup" => {
                startup = Some(match args.next().as_deref() {
                    Some("on" | "enable" | "enabled") => true,
                    Some("off" | "disable" | "disabled") => false,
                    _ => return Err("--startup requires on or off".to_owned()),
                });
            }
            "--check-updates" => {
                check_updates = Some(
                    args.next()
                        .filter(|value| !value.starts_with('-'))
                        .ok_or_else(|| "--check-updates requires an instance id".to_owned())?,
                );
            }
            "--update-mods" => {
                update_mods = Some(
                    args.next()
                        .filter(|value| !value.starts_with('-'))
                        .ok_or_else(|| "--update-mods requires an instance id".to_owned())?,
                );
            }
            "--use-account" => {
                use_account = Some(
                    args.next()
                        .filter(|value| !value.starts_with('-'))
                        .ok_or_else(|| "--use-account requires an account name".to_owned())?,
                );
            }
            "--offline" => {
                offline_name = Some(
                    args.next()
                        .filter(|value| !value.starts_with('-'))
                        .ok_or_else(|| "--offline requires a username".to_owned())?,
                );
            }
            "--play" => {
                instance_id = Some(
                    args.next()
                        .filter(|value| !value.starts_with('-'))
                        .ok_or_else(|| "--play requires an instance id".to_owned())?,
                );
            }
            "--install-mod" => {
                let target = args
                    .next()
                    .filter(|value| !value.starts_with('-'))
                    .ok_or_else(|| "--install-mod requires an instance id".to_owned())?;
                let spec = args
                    .next()
                    .filter(|value| !value.starts_with('-'))
                    .ok_or_else(|| {
                        "--install-mod requires modrinth:<project> or curseforge:<id>".to_owned()
                    })?;
                install_mod = Some((target, spec));
            }
            "--repair" => {
                repair_instance_id = Some(
                    args.next()
                        .filter(|value| !value.starts_with('-'))
                        .ok_or_else(|| "--repair requires an instance id".to_owned())?,
                );
            }
            "--import-modpack" => {
                let target = args
                    .next()
                    .filter(|value| !value.starts_with('-'))
                    .ok_or_else(|| "--import-modpack requires an instance id".to_owned())?;
                let pack_path = args
                    .next()
                    .filter(|value| !value.starts_with('-'))
                    .ok_or_else(|| "--import-modpack requires a .mrpack or .zip path".to_owned())?;
                import_pack = Some((target, pack_path));
            }
            "--export-instance" => {
                let target = args
                    .next()
                    .filter(|value| !value.starts_with('-'))
                    .ok_or_else(|| "--export-instance requires an instance id".to_owned())?;
                let destination = args
                    .next()
                    .filter(|value| !value.starts_with('-'))
                    .ok_or_else(|| {
                        "--export-instance requires a .zip destination path".to_owned()
                    })?;
                export_instance = Some((target, destination));
            }
            "--import-instance" => {
                import_instance = Some(
                    args.next()
                        .filter(|value| !value.starts_with('-'))
                        .ok_or_else(|| "--import-instance requires an archive path".to_owned())?,
                );
            }
            "--duplicate" => {
                duplicate_instance = Some(
                    args.next()
                        .filter(|value| !value.starts_with('-'))
                        .ok_or_else(|| "--duplicate requires an instance id".to_owned())?,
                );
            }
            "--with-worlds" => duplicate_with_worlds = true,
            unknown => return Err(format!("unknown option: {unknown}")),
        }
    }
    if help {
        return Ok(Action::Help);
    }
    // Version filters only shape `--list-versions`; letting them ride along
    // with another command would silently ignore what the user typed.
    if !list_versions && (show_alpha || show_beta || show_snapshots || hide_snapshots) {
        return Err("version filters require --list-versions".to_owned());
    }
    if json
        && !version
        && offline_name.is_none()
        && !list_instances
        && !status
        && !list_versions
        && !accounts_report
        && use_account.is_none()
        && check_updates.is_none()
        && update_mods.is_none()
        && duplicate_instance.is_none()
        && !clean
    {
        return Err(
            "--json refines --version, --offline, --list-versions, --list-instances, --status, --accounts or --use-account"
                .to_owned(),
        );
    }
    if clean {
        let mixed = version
            || list_versions
            || list_instances
            || status
            || accounts_report
            || use_account.is_some()
            || instance_id.is_some()
            || offline_name.is_some()
            || install_mod.is_some()
            || import_pack.is_some()
            || export_instance.is_some()
            || import_instance.is_some()
            || duplicate_instance.is_some()
            || repair_instance_id.is_some()
            || check_updates.is_some()
            || update_mods.is_some();
        if mixed {
            return Err("--clean is a standalone operation".to_owned());
        }
        return Ok(Action::Clean { json });
    }
    if accounts_report && use_account.is_some() {
        return Err("--accounts and --use-account are separate commands".to_owned());
    }
    if accounts_report || use_account.is_some() {
        let mixed = version
            || list_versions
            || list_instances
            || status
            || instance_id.is_some()
            || offline_name.is_some()
            || install_mod.is_some()
            || import_pack.is_some()
            || export_instance.is_some()
            || import_instance.is_some()
            || duplicate_instance.is_some()
            || repair_instance_id.is_some();
        if mixed {
            return Err("--accounts and --use-account are standalone commands".to_owned());
        }
        if accounts_report {
            return Ok(Action::Accounts { json });
        }
        if let Some(name) = use_account {
            return Ok(Action::UseAccount { name, json });
        }
    }
    if version {
        return Ok(Action::Version { json });
    }
    if check_updates.is_some() && update_mods.is_some() {
        return Err("--check-updates and --update-mods are separate operations".to_owned());
    }
    if check_updates.is_some() || update_mods.is_some() {
        let apply = update_mods.is_some();
        let mixed = version
            || list_versions
            || list_instances
            || status
            || accounts_report
            || use_account.is_some()
            || instance_id.is_some()
            || offline_name.is_some()
            || install_mod.is_some()
            || import_pack.is_some()
            || export_instance.is_some()
            || import_instance.is_some()
            || duplicate_instance.is_some()
            || repair_instance_id.is_some();
        if mixed {
            return Err("--check-updates and --update-mods are standalone operations".to_owned());
        }
        let target = check_updates
            .or(update_mods)
            .expect("a checked instance id is present");
        return Ok(if apply {
            Action::UpdateMods {
                instance_id: target,
                json,
            }
        } else {
            Action::CheckUpdates {
                instance_id: target,
                json,
            }
        });
    }
    if list_instances && status {
        return Err("--list-instances and --status are separate reports".to_owned());
    }
    if (list_instances || status)
        && (instance_id.is_some()
            || offline_name.is_some()
            || install_mod.is_some()
            || import_pack.is_some()
            || export_instance.is_some()
            || import_instance.is_some()
            || duplicate_instance.is_some()
            || repair_instance_id.is_some()
            || list_versions)
    {
        return Err("--list-instances and --status are standalone reports".to_owned());
    }
    if list_instances {
        return Ok(Action::ListInstances { json });
    }
    if status {
        return Ok(Action::Status { json });
    }
    if list_versions && (offline_name.is_some() || instance_id.is_some() || install_mod.is_some()) {
        return Err(
            "--list-versions cannot be combined with --offline, --play or --install-mod".to_owned(),
        );
    }
    if install_mod.is_some() && (instance_id.is_some() || offline_name.is_some()) {
        return Err("--install-mod cannot be combined with --play or --offline".to_owned());
    }
    if repair_instance_id.is_some()
        && (instance_id.is_some()
            || offline_name.is_some()
            || install_mod.is_some()
            || import_pack.is_some()
            || list_versions)
    {
        return Err("--repair is a standalone operation".to_owned());
    }
    if import_pack.is_some() && (instance_id.is_some() || offline_name.is_some()) {
        return Err("--import-modpack cannot be combined with --play or --offline".to_owned());
    }
    if export_instance.is_some()
        && (instance_id.is_some()
            || offline_name.is_some()
            || install_mod.is_some()
            || import_pack.is_some()
            || import_instance.is_some()
            || duplicate_instance.is_some()
            || repair_instance_id.is_some()
            || list_versions)
    {
        return Err("--export-instance is a standalone operation".to_owned());
    }
    if import_instance.is_some()
        && (instance_id.is_some()
            || offline_name.is_some()
            || install_mod.is_some()
            || import_pack.is_some()
            || duplicate_instance.is_some()
            || repair_instance_id.is_some()
            || list_versions)
    {
        return Err("--import-instance is a standalone operation".to_owned());
    }
    if install_mod.is_some() && import_pack.is_some() {
        return Err("--install-mod and --import-modpack are separate operations".to_owned());
    }
    if duplicate_with_worlds && duplicate_instance.is_none() {
        return Err("--with-worlds requires --duplicate".to_owned());
    }
    if let Some(duplicate_id) = duplicate_instance {
        let mixed = version
            || list_versions
            || list_instances
            || status
            || instance_id.is_some()
            || offline_name.is_some()
            || install_mod.is_some()
            || import_pack.is_some()
            || export_instance.is_some()
            || import_instance.is_some()
            || repair_instance_id.is_some();
        if mixed {
            return Err("--duplicate is a standalone operation".to_owned());
        }
        return Ok(Action::Duplicate {
            instance_id: duplicate_id,
            saves: duplicate_with_worlds,
            json,
        });
    }
    if list_versions {
        return Ok(Action::ListVersions {
            show_alpha,
            show_beta,
            show_snapshots,
            json,
        });
    }
    if let Some((instance_id, spec)) = install_mod {
        return Ok(Action::InstallMod { instance_id, spec });
    }
    if let Some(instance_id) = repair_instance_id {
        return Ok(Action::Repair { instance_id });
    }
    if let Some((instance_id, destination)) = export_instance {
        return Ok(Action::ExportInstance {
            instance_id,
            destination,
        });
    }
    if let Some(archive) = import_instance {
        return Ok(Action::ImportInstance { archive });
    }
    if let Some((instance_id, pack_path)) = import_pack {
        return Ok(Action::ImportPack {
            instance_id,
            pack_path,
        });
    }
    if let Some(instance_id) = instance_id {
        return Ok(Action::Play {
            instance_id,
            username: offline_name,
        });
    }
    if let Some(name) = offline_name {
        return Ok(Action::Offline { name, json });
    }
    if let Some(enabled) = startup {
        return Ok(Action::Startup { enabled, json });
    }
    Ok(Action::Gui {
        hidden: tray_only,
        replace_pid,
    })
}

fn usage() -> &'static str {
    "Kaelis — Rust Minecraft Java launcher\n\
     Usage:\n\
       kaelis [--tray | --help | --version]\n\
       kaelis --list-versions [--show-alpha] [--show-beta] [--show-snapshots]\n\
       kaelis --offline <username>\n\
       kaelis --play <instance-id> [--offline <username>]\n\
       kaelis --install-mod <instance-id> <modrinth:project|curseforge:id|slug>\n\
       kaelis --repair <instance-id>\n\
       kaelis --import-modpack <instance-id> <pack.mrpack|pack.zip>\n\
       kaelis --export-instance <instance-id> <destination.kaelis.zip>\n\
       kaelis --import-instance <kaelis.zip|prism.zip|curseforge.zip|pack.zip>\n\
       kaelis --duplicate <instance-id> [--with-worlds] [--json]\n\
       kaelis --list-instances [--json]\n\
       kaelis --status [--json]\n\
       kaelis --clean [--json]\n\
       kaelis --accounts [--json]\n\
       kaelis --use-account <name> [--json]\n\
       kaelis --startup <on|off> [--json]\n\
       kaelis --check-updates <instance-id> [--json]\n\
       kaelis --update-mods <instance-id> [--json]\n\
     With no arguments, open the Kaelis desktop launcher. --replace-pid is\n\
     written by the in-place updater: it waits for the process being replaced\n\
     before claiming the launcher. --tray opens it\n\
     hidden in the notification area, which is how the sign-in shortcut starts.\n\
     --play without --offline uses the saved offline account that is active, so\n\
     a command-line launch and the desktop launch agree.\n\
     --use-account switches the identity the next launch uses; an unknown but\n\
     valid offline username is added to the saved list. It changes no token, so\n\
     a Microsoft row needs a token stored by a previous GUI sign-in.\n\
     --install-mod also installs every required dependency, and --repair installs\n\
     every required mod that the instance is missing.\n\
     --check-updates hashes installed mods and asks Modrinth for the newest\n\
     compatible version of each; --update-mods also downloads and verifies every\n\
     update, keeping disabled jars disabled.\n\
     --export-instance writes a portable archive. --import-instance reads\n\
     Kaelis, Prism/MultiMC, and CurseForge archives and loose game-folder zips,\n\
     creating an instance under a free id.\n\
     --duplicate copies mods, packs, shaders, settings, and notes under a free\n\
     id; add --with-worlds to copy saves too. Logs and crash reports never copy.\n\
     --clean erases logs, crash reports, interrupted downloads, loader scratch,\n\
     and stale launcher state from every instance, shares game files that predate\n\
     the shared store, and prunes cache no instance references any more. It never\n\
     touches saves, mods, configs, resource packs, shaders, or screenshots.\n\
     --json prints one machine-readable document instead of prose; every report\n\
     is stable across versions so scripts and MCP servers can parse it.\n\
     --startup on adds one per-user sign-in entry that opens Kaelis in the tray;\n\
     --startup off removes it."
}

fn effective_loader(instance: &Instance) -> String {
    kaelis_api::modmeta::detect_loader(&instance.root.join("mods"))
        .map(str::to_owned)
        .unwrap_or_else(|| instance.loader.clone())
}

fn install_mod(instance_id: &str, spec: &str) -> ExitCode {
    // A bare project slug is convenient for scripts and defaults to Modrinth.
    let (provider, project) = match spec.split_once(':') {
        Some((provider, project)) => {
            let provider = match provider.to_ascii_lowercase().as_str() {
                "modrinth" => kaelis_api::mods::ModProvider::Modrinth,
                "curseforge" => kaelis_api::mods::ModProvider::CurseForge,
                other => {
                    eprintln!("[Kaelis] unknown provider {other}; use modrinth or curseforge");
                    return ExitCode::from(2);
                }
            };
            (provider, project)
        }
        None => (kaelis_api::mods::ModProvider::Modrinth, spec),
    };
    let instance = match Instance::load(instance_id) {
        Ok(instance) => instance,
        Err(error) => {
            eprintln!("[Kaelis] could not load instance {instance_id}: {error}");
            return ExitCode::FAILURE;
        }
    };
    if instance.loader.eq_ignore_ascii_case("vanilla") {
        eprintln!("[Kaelis] mods require a Fabric, Quilt, Forge or NeoForge instance");
        return ExitCode::FAILURE;
    }
    let runtime = match runtime() {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("[Kaelis] {error}");
            return ExitCode::FAILURE;
        }
    };
    let http = match http_client() {
        Ok(http) => http,
        Err(error) => {
            eprintln!("[Kaelis] {error}");
            return ExitCode::FAILURE;
        }
    };
    // CurseForge needs no stored credential: its catalogue is read through the
    // public mirror of the v1 API, and an approved key is an optional upgrade.
    let platforms = kaelis_api::mods::ModPlatformClient::new(http);
    let loader = effective_loader(&instance);
    let mut item = kaelis_api::mods::ModSearchItem {
        provider,
        id: project.to_owned(),
        // A CurseForge spec may be a slug or an id; the slug field carries it
        // so a slug-only spec still resolves while a real id is used directly.
        slug: project.to_owned(),
        title: project.to_owned(),
        description: String::new(),
        downloads: 0,
        icon_url: None,
        ..kaelis_api::mods::ModSearchItem::default()
    };
    if provider == kaelis_api::mods::ModProvider::Modrinth
        && let Some(resolved) =
            runtime.block_on(platforms.resolve_project(project, &instance.mc_version, &loader))
    {
        item = resolved;
    }
    let mods_dir = instance.root.join("mods");
    match runtime.block_on(platforms.install_with_dependencies(
        &item,
        &instance.mc_version,
        &loader,
        &mods_dir,
        true,
    )) {
        Ok(report) => {
            println!("{}", report.summary());
            for path in &report.installed {
                println!("  {}", path.display());
            }
            for note in &report.notes {
                println!("note: {note}");
            }
            for warning in &report.warnings {
                eprintln!("[Kaelis] warning: {warning}");
            }
            // Installing one mod can expose ids that only a repair pass can
            // settle, such as Fabric API's virtual modules.
            let repair = runtime.block_on(kaelis_api::repair::repair_environment(
                &platforms,
                &instance.mc_version,
                &loader,
                &mods_dir,
            ));
            for note in &repair.notes {
                println!("repair: {note}");
            }
            for warning in &repair.warnings {
                eprintln!("[Kaelis] repair warning: {warning}");
            }
            if !repair.unresolved.is_empty() {
                eprintln!(
                    "[Kaelis] unresolved dependencies: {}",
                    repair.unresolved.join(", ")
                );
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("[Kaelis] mod install failed: {error}");
            ExitCode::FAILURE
        }
    }
}

fn repair_instance(instance_id: &str) -> ExitCode {
    let instance = match Instance::load(instance_id) {
        Ok(instance) => instance,
        Err(error) => {
            eprintln!("[Kaelis] could not load instance {instance_id}: {error}");
            return ExitCode::FAILURE;
        }
    };
    if instance.loader.eq_ignore_ascii_case("vanilla") {
        eprintln!("[Kaelis] mods require a Fabric, Quilt, Forge or NeoForge instance");
        return ExitCode::FAILURE;
    }
    let runtime = match runtime() {
        Ok(runtime) => runtime,
        Err(error) => return fail(error),
    };
    let http = match http_client() {
        Ok(http) => http,
        Err(error) => return fail(error),
    };
    // CurseForge needs no stored credential: its catalogue is read through the
    // public mirror of the v1 API, and an approved key is an optional upgrade.
    let platforms = kaelis_api::mods::ModPlatformClient::new(http);
    let loader = effective_loader(&instance);
    let report = runtime.block_on(kaelis_api::repair::repair_environment(
        &platforms,
        &instance.mc_version,
        &loader,
        &instance.root.join("mods"),
    ));
    println!("{}", report.summary());
    for path in &report.installed {
        println!("  {}", path.display());
    }
    for note in &report.notes {
        println!("note: {note}");
    }
    for warning in &report.warnings {
        eprintln!("[Kaelis] warning: {warning}");
    }
    if !report.unresolved.is_empty() {
        eprintln!(
            "[Kaelis] unresolved dependencies: {}",
            report.unresolved.join(", ")
        );
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// Compare installed mods with Modrinth, optionally applying every update.
fn check_mod_updates(instance_id: &str, json: bool, apply: bool) -> ExitCode {
    let instance = match Instance::load(instance_id) {
        Ok(instance) => instance,
        Err(error) => {
            eprintln!("[Kaelis] could not load instance {instance_id}: {error}");
            return ExitCode::FAILURE;
        }
    };
    if instance.loader.eq_ignore_ascii_case("vanilla") {
        eprintln!("[Kaelis] mod updates require a Fabric, Quilt, Forge or NeoForge instance");
        return ExitCode::FAILURE;
    }
    let runtime = match runtime() {
        Ok(runtime) => runtime,
        Err(error) => return fail(error),
    };
    let http = match http_client() {
        Ok(http) => http,
        Err(error) => return fail(error),
    };
    let report = match runtime.block_on(kaelis_api::updates::check_updates(&http, &instance)) {
        Ok(report) => report,
        Err(error) => return fail(format!("could not check mod updates: {error}")),
    };
    let mods_dir = instance.root.join("mods");
    let mut applied = Vec::new();
    let mut failures = Vec::new();
    if apply {
        for update in &report.updates {
            match runtime.block_on(kaelis_api::updates::apply_update(&http, &mods_dir, update)) {
                Ok(path) => applied.push(
                    path.file_name()
                        .map(|name| name.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                ),
                Err(error) => failures.push(format!("{}: {error}", update.title)),
            }
        }
    }
    if json {
        print_json(serde_json::json!({
            "instance": instance.id,
            "mc_version": instance.mc_version,
            "loader": instance.loader,
            "checked": report.checked,
            "up_to_date": report.up_to_date,
            "unmatched": report.unmatched,
            "skipped": report.skipped,
            "updates": report.updates,
            "applied": applied,
            "failed": failures,
        }));
    } else {
        println!("{}", report.summary());
        for update in &report.updates {
            println!(
                "  {}  {} → {}{} ({})",
                update.title,
                update.current_file,
                update.latest_version,
                if update.channel == "release" {
                    String::new()
                } else {
                    format!(" [{}]", update.channel)
                },
                kaelis_api::portable::human_bytes(update.size)
            );
        }
        if report.skipped > 0 {
            println!(
                "  skipped {} file(s) beyond the per-run request cap",
                report.skipped
            );
        }
        if apply {
            for name in &applied {
                println!("updated {name}");
            }
        }
        for failure in &failures {
            eprintln!("[Kaelis] update failed: {failure}");
        }
    }
    if failures.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn import_pack(instance_id: &str, pack_path: &str) -> ExitCode {
    let instance = match Instance::load(instance_id) {
        Ok(instance) => instance,
        Err(error) => {
            eprintln!("[Kaelis] could not load instance {instance_id}: {error}");
            return ExitCode::FAILURE;
        }
    };
    let runtime = match runtime() {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("[Kaelis] {error}");
            return ExitCode::FAILURE;
        }
    };
    let http = match http_client() {
        Ok(http) => http,
        Err(error) => {
            eprintln!("[Kaelis] {error}");
            return ExitCode::FAILURE;
        }
    };
    match runtime.block_on(kaelis_api::mrpack::install_mrpack(
        &http,
        std::path::Path::new(pack_path),
        &instance.root,
    )) {
        Ok(count) => {
            println!("Imported {count} files into {}.", instance.root.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("[Kaelis] modpack import failed: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Write one portable archive for a saved instance.
fn export_instance(instance_id: &str, destination: &str) -> ExitCode {
    let instance = match Instance::load(instance_id) {
        Ok(instance) => instance,
        Err(error) => {
            eprintln!("[Kaelis] could not load instance {instance_id}: {error}");
            return ExitCode::FAILURE;
        }
    };
    match kaelis_api::portable::export_instance(&instance, std::path::Path::new(destination)) {
        Ok(report) => {
            println!("{} → {destination}", report.summary());
            for skipped in report.skipped.iter().take(10) {
                println!("  skipped {skipped}");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("[Kaelis] instance export failed: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Copy one saved instance under a fresh id, reporting real file counts.
fn duplicate_instance(instance_id: &str, saves: bool, json: bool) -> ExitCode {
    let instance = match Instance::load(instance_id) {
        Ok(instance) => instance,
        Err(error) => {
            eprintln!("[Kaelis] could not load instance {instance_id}: {error}");
            return ExitCode::FAILURE;
        }
    };
    let options = DuplicateOptions {
        content: true,
        saves,
        settings: true,
    };
    match instance.duplicate(options) {
        Ok(report) => {
            if json {
                print_json(serde_json::json!({
                    "source": instance_id,
                    "id": report.instance.id,
                    "name": report.instance.name,
                    "root": report.instance.root,
                    "mc_version": report.instance.mc_version,
                    "loader": report.instance.loader,
                    "files": report.files,
                    "bytes": report.bytes,
                    "skipped": report.skipped,
                }));
            } else {
                println!("{} ({})", report.summary(), report.instance.id);
                for skipped in report.skipped.iter().take(10) {
                    println!("  skipped {skipped}");
                }
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("[Kaelis] instance duplicate failed: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Unpack a portable archive into the live instances folder.
fn import_instance(archive: &str) -> ExitCode {
    let path = std::path::Path::new(archive);
    let probe = match kaelis_api::foreign::probe_archive(path) {
        Ok(probe) => probe,
        Err(error) => {
            eprintln!("[Kaelis] this is not a recognisable instance: {error}");
            return ExitCode::FAILURE;
        }
    };
    let instances = Instance::instances_dir();
    if probe.kind == kaelis_api::foreign::ForeignKind::Modrinth {
        eprintln!(
            "[Kaelis] this is a Modrinth pack: open Kaelis and drop it on Content, or use --import-modpack."
        );
        return ExitCode::FAILURE;
    }
    let result = if probe.kind == kaelis_api::foreign::ForeignKind::Kaelis {
        kaelis_api::portable::import_instance(path, &instances)
            .map(|report| (report.summary(), report.instance.id))
            .map_err(|error| error.to_string())
    } else {
        kaelis_api::foreign::import_foreign_archive(path, &probe, &instances, "")
            .map(|report| (report.summary(), report.instance.id))
            .map_err(|error| error.to_string())
    };
    match result {
        Ok((summary, id)) => {
            println!("{summary} ({id})");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("[Kaelis] instance import failed: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Print one JSON document on stdout. Machine consumers read only this stream;
/// warnings stay on stderr so a parse cannot be corrupted by diagnostics.
fn print_json(value: serde_json::Value) {
    match serde_json::to_string_pretty(&value) {
        Ok(text) => println!("{text}"),
        Err(error) => eprintln!("[Kaelis] could not encode JSON: {error}"),
    }
}

fn instance_mod_count(instance: &Instance) -> usize {
    std::fs::read_dir(instance.root.join("mods"))
        .map(|entries| {
            entries
                .flatten()
                .filter(|entry| {
                    entry
                        .path()
                        .extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("jar"))
                })
                .count()
        })
        .unwrap_or(0)
}

fn short_uuid(uuid: &str) -> String {
    if uuid.len() >= 8 {
        format!("{}…", &uuid[..8])
    } else if uuid.is_empty() {
        "no profile id yet".to_owned()
    } else {
        uuid.to_owned()
    }
}

/// Saved identities and the one the next launch prefers.
fn list_accounts(json: bool) -> ExitCode {
    let settings = match kaelis_api::accounts::try_load_settings() {
        Ok(settings) => settings,
        Err(error) => return fail(format!("could not read settings: {error}")),
    };
    let accounts = migrated_accounts(&settings);
    let active = active_account(&settings, &accounts);
    let is_active = |account: &kaelis_api::accounts::SavedAccount| {
        active.is_some_and(|active| {
            active.kind == account.kind && active.name.eq_ignore_ascii_case(&account.name)
        })
    };
    if json {
        let records = accounts
            .iter()
            .map(|account| {
                serde_json::json!({
                    "kind": account.kind.as_str(),
                    "name": account.name,
                    "uuid": account.uuid,
                    "added_unix": account.added_unix,
                    "active": is_active(account),
                })
            })
            .collect::<Vec<_>>();
        print_json(serde_json::json!({
            "count": records.len(),
            "active": active.map(|account| serde_json::json!({
                "kind": account.kind.as_str(),
                "name": account.name,
                "uuid": account.uuid,
            })),
            "accounts": records,
        }));
        return ExitCode::SUCCESS;
    }
    if accounts.is_empty() {
        println!("no saved accounts yet");
        return ExitCode::SUCCESS;
    }
    match active {
        Some(account) => println!(
            "{} saved account{} · active: {} ({})",
            accounts.len(),
            if accounts.len() == 1 { "" } else { "s" },
            account.name,
            account.kind.label().to_ascii_lowercase()
        ),
        None => println!(
            "{} saved account{} · none active",
            accounts.len(),
            if accounts.len() == 1 { "" } else { "s" }
        ),
    }
    for account in &accounts {
        println!(
            "  {} {:<18} {:<10} {}",
            if is_active(account) { "*" } else { " " },
            account.name,
            account.kind.label().to_ascii_lowercase(),
            short_uuid(&account.uuid)
        );
    }
    ExitCode::SUCCESS
}

/// Choose the identity the next launch uses. No credential is read or written.
fn use_account(name: &str, json: bool) -> ExitCode {
    let account = match switch_account(name) {
        Ok(account) => account,
        Err(error) => return fail(format!("could not switch account: {error}")),
    };
    if json {
        print_json(serde_json::json!({
            "active": {
                "kind": account.kind.as_str(),
                "name": account.name,
                "uuid": account.uuid,
            },
            "restart_required": true,
        }));
        return ExitCode::SUCCESS;
    }
    println!(
        "Active account: {} ({})",
        account.name,
        account.kind.label().to_ascii_lowercase()
    );
    println!("Takes effect on the next Kaelis launch.");
    ExitCode::SUCCESS
}

/// Report every saved instance without touching the network.
fn list_instances(json: bool) -> ExitCode {
    let instances = match Instance::load_all() {
        Ok(instances) => instances,
        Err(error) => return fail(format!("could not read instances: {error}")),
    };
    if json {
        let records = instances
            .iter()
            .map(|instance| {
                serde_json::json!({
                    "id": instance.id,
                    "name": instance.name,
                    "mc_version": instance.mc_version,
                    "loader": effective_loader(instance),
                    "root": instance.root.display().to_string(),
                    "mods": instance_mod_count(instance),
                    "ram_mb": instance.ram_mb,
                    "group": instance.group,
                    "last_played_unix": instance.last_played_unix,
                })
            })
            .collect::<Vec<_>>();
        print_json(serde_json::json!({
            "count": records.len(),
            "instances": records,
        }));
        return ExitCode::SUCCESS;
    }
    if instances.is_empty() {
        println!("no instances yet");
        return ExitCode::SUCCESS;
    }
    for instance in &instances {
        println!(
            "{}  {}  {}  {}  {} mods",
            instance.id,
            instance.name,
            instance.mc_version,
            effective_loader(instance),
            instance_mod_count(instance)
        );
    }
    ExitCode::SUCCESS
}

/// Report the local environment: paths, Java, and instance inventory size.
fn status(json: bool) -> ExitCode {
    let instances_dir = Instance::instances_dir();
    let data_dir = instances_dir
        .parent()
        .map(std::path::Path::to_path_buf)
        .unwrap_or_else(|| instances_dir.clone());
    let instances = Instance::load_all().unwrap_or_default();
    let java = kaelis_api::runtime::java_on_path()
        .or_else(kaelis_api::runtime::system_java)
        .map(|path| path.display().to_string());
    let settings = load_settings();
    let accounts = migrated_accounts(&settings);
    let active = active_account(&settings, &accounts);
    if json {
        print_json(serde_json::json!({
            "name": kaelis_core::brand::LAUNCHER_NAME,
            "version": env!("CARGO_PKG_VERSION"),
            "platform": kaelis_core::brand::build_platform(),
            "profile": if cfg!(debug_assertions) { "debug" } else { "release" },
            "data_dir": data_dir.display().to_string(),
            "instances_dir": instances_dir.display().to_string(),
            "instances": instances.len(),
            "accounts": accounts.len(),
            "active_account": active.map(|account| serde_json::json!({
                "kind": account.kind.as_str(),
                "name": account.name,
                "uuid": account.uuid,
            })),
            "java": java,
            "website": kaelis_core::brand::WEBSITE,
        }));
        return ExitCode::SUCCESS;
    }
    println!(
        "{} {}",
        kaelis_core::brand::LAUNCHER_NAME,
        env!("CARGO_PKG_VERSION")
    );
    println!("platform: {}", kaelis_core::brand::build_platform());
    println!("data: {}", data_dir.display());
    println!("instances: {}", instances.len());
    println!(
        "accounts: {}{}",
        accounts.len(),
        active.map_or_else(String::new, |account| format!(
            " · active {} ({})",
            account.name,
            account.kind.label().to_ascii_lowercase()
        ))
    );
    println!("java: {}", java.as_deref().unwrap_or("not found yet"));
    ExitCode::SUCCESS
}

fn runtime() -> Result<tokio::runtime::Runtime, String> {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .map_err(|error| format!("could not start Tokio runtime: {error}"))
}

fn http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(kaelis_core::brand::user_agent())
        .connect_timeout(std::time::Duration::from_secs(10))
        .timeout(std::time::Duration::from_secs(60))
        // An idle launcher should own no sockets. Keep a couple alive for the
        // next click and close everything shortly after the last request; the
        // old 90 s default held connections for a minute and a half of doing
        // nothing.
        .pool_idle_timeout(std::time::Duration::from_secs(15))
        .pool_max_idle_per_host(2)
        .redirect(https_redirects_only())
        .build()
        .map_err(|error| format!("could not create HTTP client: {error}"))
}

const MAX_REDIRECTS: usize = 10;

fn redirect_chain_is_allowed(next: &reqwest::Url, previous: &[reqwest::Url]) -> bool {
    previous.len() <= MAX_REDIRECTS
        && next.scheme() == "https"
        && previous.iter().all(|url| url.scheme() == "https")
}

fn https_redirects_only() -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::custom(|attempt| {
        if redirect_chain_is_allowed(attempt.url(), attempt.previous()) {
            attempt.follow()
        } else {
            attempt.error(std::io::Error::other(
                "refusing an unsafe or overlong redirect chain",
            ))
        }
    })
}

fn list_versions(show_alpha: bool, show_beta: bool, show_snapshots: bool, json: bool) -> ExitCode {
    let runtime = match runtime() {
        Ok(runtime) => runtime,
        Err(error) => return fail(error),
    };
    let client = match http_client() {
        Ok(client) => client,
        Err(error) => return fail(error),
    };
    let manifest = match runtime.block_on(kaelis_api::versions::fetch_manifest(&client)) {
        Ok(manifest) => manifest,
        Err(error) => return fail(format!("could not load Mojang version manifest: {error}")),
    };
    let versions =
        kaelis_api::versions::filter_versions(&manifest, show_alpha, show_beta, show_snapshots)
            .into_iter()
            .take(30)
            .collect::<Vec<_>>();
    if json {
        print_json(serde_json::json!({
            "latest": {
                "release": manifest.latest.release,
                "snapshot": manifest.latest.snapshot,
            },
            "count": versions.len(),
            "versions": versions
                .iter()
                .map(|version| serde_json::json!({
                    "id": version.id,
                    "type": version.kind,
                    "released": version.release_time,
                }))
                .collect::<Vec<_>>(),
        }));
        return ExitCode::SUCCESS;
    }
    for version in versions {
        println!("{}  [{}]", version.id, version.kind);
    }
    ExitCode::SUCCESS
}

/// Resolve the offline identity for a headless launch.
///
/// The GUI and CLI share one saved account list, so a player who picked an
/// offline profile in the window should not silently launch as `Player` from a
/// script. A Microsoft identity cannot be used here because its access token
/// is minted inside the GUI, and that is stated rather than guessed at.
fn headless_identity(requested: Option<&str>) -> Result<String, String> {
    if let Some(name) = requested {
        return Ok(name.to_owned());
    }
    let settings = load_settings();
    let accounts = migrated_accounts(&settings);
    match active_account(&settings, &accounts) {
        Some(account) if account.kind == AccountKind::Offline => Ok(account.name.clone()),
        Some(account) => Err(format!(
            "the active account is Microsoft ({}) and command-line launches are offline-only; pass --offline <username> to choose an identity",
            account.name
        )),
        None => Ok("Player".to_owned()),
    }
}

fn play_instance(instance_id: &str, username: Option<&str>) -> ExitCode {
    let username = match headless_identity(username) {
        Ok(username) => username,
        Err(error) => return fail(error),
    };
    let runtime = match runtime() {
        Ok(runtime) => runtime,
        Err(error) => return fail(error),
    };
    let mut instance = match Instance::load(instance_id) {
        Ok(instance) => instance,
        Err(error) => return fail(format!("could not load instance: {error}")),
    };
    // A headless launch gets the same guarantee as the Play button: whatever
    // is missing is fetched from Mojang's metadata first, so a scripted launch
    // on a fresh machine works without a repair step of its own.
    let readiness = kaelis_api::health::check(&instance);
    if !readiness.ready() {
        let http = match http_client() {
            Ok(http) => http,
            Err(error) => return fail(error),
        };
        println!("[Kaelis] {}", readiness.summary());
        let repaired = runtime.block_on(kaelis_api::health::repair(
            &http,
            &mut instance,
            |update| match update {
                kaelis_api::health::RepairProgress::Message(message) => {
                    println!("[Kaelis] {message}");
                }
                kaelis_api::health::RepairProgress::Download { completed, total }
                    if completed == total =>
                {
                    println!("[Kaelis] downloaded {completed} file(s)");
                }
                kaelis_api::health::RepairProgress::Download { .. } => {}
            },
        ));
        match repaired {
            Ok(report) => println!("[Kaelis] {}", report.summary()),
            Err(error) => return fail(error),
        }
    }
    let profile = offline_profile(&username);
    let identity = LaunchIdentity::offline(profile.name, profile.uuid);
    let log = EphemeralLog::new(20_000);
    match runtime.block_on(run_instance(instance, identity, log.clone(), |_| {}, None)) {
        Ok(status) if status.success() => {
            log.clear();
            ExitCode::SUCCESS
        }
        Ok(status) => {
            log.clear();
            fail(format!("Minecraft exited with {status}"))
        }
        Err(error) => {
            log.clear();
            fail(format!("could not launch Minecraft: {error}"))
        }
    }
}

fn run_gui(handoff: Option<HandoffServer>, start_hidden: bool) -> ExitCode {
    let runtime = match runtime() {
        Ok(runtime) => runtime,
        Err(error) => return fail(error),
    };
    let client = match http_client() {
        Ok(client) => client,
        Err(error) => return fail(error),
    };
    // The sweeper's first tick fires immediately, so it already performs the
    // startup sweep on the runtime instead of walking the temp folder on the
    // thread that is about to create the window. Later ticks are 15 minutes
    // apart: stale staging files have an hour of grace, so a tighter timer
    // would only spend wake-ups on a directory that is almost always clean.
    let sweeper = kaelis_core::sweeper::spawn_background_sweeper(runtime.handle(), 900, 3600);
    // A newer build retires the copies a portable folder or a manual download
    // left behind, so only one launcher remains next to the running one. That
    // walk has no deadline, so it runs on the worker pool while the window is
    // being created instead of in front of it.
    let retire = runtime.spawn_blocking(|| {
        kaelis_core::sweeper::retire_older_builds(env!("CARGO_PKG_VERSION"));
    });
    drop(retire);
    let handle = runtime.handle().clone();
    // One settings read serves the window size and the app; the constructor
    // takes the same value instead of parsing the file a second time in front
    // of the first frame.
    let launcher_settings = kaelis_api::load_settings();
    // Capture runs may ask for a larger stage so the marketing stills stay
    // crisp; the shipping default is the compact window that leaves room on a
    // 1366×768 laptop.
    let window_size = if std::env::var_os("KAELIS_SCREENSHOT").is_some() {
        match (
            std::env::var("KAELIS_SCREENSHOT_WIDTH")
                .ok()
                .and_then(|value| value.parse::<f32>().ok()),
            std::env::var("KAELIS_SCREENSHOT_HEIGHT")
                .ok()
                .and_then(|value| value.parse::<f32>().ok()),
        ) {
            (Some(width), Some(height)) => [width, height],
            _ => [1080.0, 700.0],
        }
    } else {
        // The size the user last settled on. Values outside the window's own
        // minimum, or absurd enough to come from a corrupt file, fall back to
        // the default instead of opening a sliver or an off-screen panel.
        restored_window_size(launcher_settings.window_size)
    };
    // The instance list, its cards, the accounts and the automation rules are
    // read while the graphics context is being created, so they are already
    // in memory when the first frame asks for them.
    let preload = std::sync::Arc::new(std::sync::Mutex::new(kaelis_gui::start_preload(
        launcher_settings.clone(),
    )));
    // The app creator is consumed by a backend that fails before the window
    // exists, so the handoff server and sweeper wait in slots that only the
    // attempt that really starts the event loop takes from.
    let handoff = std::sync::Arc::new(std::sync::Mutex::new(handoff));
    let sweeper = std::sync::Arc::new(std::sync::Mutex::new(Some(sweeper)));
    // A remote-desktop or virtual-machine session can expose only OpenGL 1.1,
    // which the glow renderer refuses; Direct3D 12 (and its WARP software
    // adapter) still works there, so wgpu is the fallback rather than a crash.
    let requested = std::env::var("KAELIS_RENDERER").ok();
    let mut failures = Vec::new();
    for (renderer, label) in renderer_attempts(requested.as_deref()) {
        let options = native_options(renderer, window_size, start_hidden);
        let handoff = std::sync::Arc::clone(&handoff);
        let sweeper = std::sync::Arc::clone(&sweeper);
        let preload = std::sync::Arc::clone(&preload);
        let client = client.clone();
        let handle = handle.clone();
        let launcher_settings = launcher_settings.clone();
        match eframe::run_native(
            kaelis_core::brand::LAUNCHER_NAME,
            options,
            Box::new(move |creation| {
                let handoff = handoff.lock().ok().and_then(|mut slot| slot.take());
                let preload = preload.lock().ok().and_then(|mut slot| slot.take());
                let sweeper = match sweeper.lock().ok().and_then(|mut slot| slot.take()) {
                    Some(sweeper) => sweeper,
                    // Only a retry reaches this: keep the same app shape with
                    // a finished task instead of a second sweeper.
                    None => handle.spawn(async {}),
                };
                let app = kaelis_gui::KaelisApp::new(
                    creation,
                    client,
                    handle,
                    sweeper,
                    handoff,
                    launcher_settings,
                    start_hidden,
                    window_size,
                    preload,
                );
                Ok(Box::new(app))
            }),
        ) {
            Ok(()) => {
                // The window is gone, so nothing this process staged is still
                // in use: empty the staging root before the process exits.
                let _ = kaelis_core::sweeper::sweep_stale(0);
                return ExitCode::SUCCESS;
            }
            Err(error) => {
                // A terminal launch and the packaged build both deserve the
                // reason: the fallback hides it otherwise.
                eprintln!(
                    "[{}] {label} renderer unavailable: {error}",
                    kaelis_core::brand::LAUNCHER_NAME
                );
                failures.push(format!("{label}: {error}"));
            }
        }
    }
    report_startup_error(&failures.join("\n"));
    ExitCode::FAILURE
}

/// Which backends to try, in order. `KAELIS_RENDERER=glow|wgpu` pins one for
/// diagnostics; otherwise OpenGL runs first because it starts fastest, and wgpu
/// catches the drivers where a remote session only offers OpenGL 1.1.
fn renderer_attempts(requested: Option<&str>) -> Vec<(eframe::Renderer, &'static str)> {
    match requested
        .map(|value| value.trim().to_ascii_lowercase())
        .as_deref()
    {
        Some("glow" | "opengl") => vec![(eframe::Renderer::Glow, "OpenGL")],
        Some("wgpu") => vec![(eframe::Renderer::Wgpu, "wgpu")],
        _ => vec![
            (eframe::Renderer::Glow, "OpenGL"),
            (eframe::Renderer::Wgpu, "wgpu"),
        ],
    }
}

/// Smallest window the launcher will let itself be dragged down to.
///
/// The height is what is left once the fixed chrome is removed: the header
/// strip, the footer, the central margins, and the 220 pt floor the Content
/// browse body sets for its two panes. Every page body outside that floor
/// scrolls, so nothing has to grow to fit.
const MIN_WINDOW_SIZE: [f32; 2] = [720.0, 300.0];

/// The inner size a first launch opens at: compact enough to leave most of a
/// 1366×768 screen free, large enough for the five tabs, the overview cards and
/// one list pane without scrolling sideways.
const DEFAULT_WINDOW_SIZE: [f32; 2] = [960.0, 600.0];

/// The inner size to open the window at.
///
/// Only a plausible saved size is restored: below the window's own minimum, or
/// large enough to be a corrupt value, the default is used instead. `[0.0, 0.0]`
/// means "never resized", so a first launch is never a guess.
fn restored_window_size(saved: [f32; 2]) -> [f32; 2] {
    let [min_width, min_height] = MIN_WINDOW_SIZE;
    if (min_width..=8192.0).contains(&saved[0]) && (min_height..=8192.0).contains(&saved[1]) {
        saved
    } else {
        DEFAULT_WINDOW_SIZE
    }
}

fn native_options(
    renderer: eframe::Renderer,
    window_size: [f32; 2],
    start_hidden: bool,
) -> eframe::NativeOptions {
    eframe::NativeOptions {
        renderer,
        viewport: eframe::egui::ViewportBuilder::default()
            // A sign-in launch stays invisible until the user asks for it; an
            // ordinary launch shows its window immediately. The window keeps
            // the toolkit's default taskbar entry, so it can always be found
            // and restored from the shell.
            .with_visible(!start_hidden)
            // The window paints its own header, so this title is never drawn,
            // but the shell reads it for the taskbar button and Alt+Tab. It is
            // also the prefix `platform::main_window` looks for.
            .with_title(kaelis_core::brand::LAUNCHER_NAME)
            // Compact default that leaves most of a 1366×768 laptop free;
            // eframe restores the last size and position once moved.
            .with_inner_size(window_size)
            .with_min_inner_size(MIN_WINDOW_SIZE)
            // The launcher draws its own header strip, drag handle, and window
            // controls, so the native title bar is redundant chrome: removing
            // it leaves the panel edge to edge and takes the OS frame's work
            // out of every paint.
            .with_decorations(false)
            .with_resizable(true)
            .with_icon(kaelis_gui::window_icon())
            // Wayland/X11 use the app id to match the window to its desktop
            // entry, so the icon and name are right in the taskbar.
            //
            //
            // The surface stays opaque on purpose. The launcher paints every
            // pixel it owns, so a transparent window would buy nothing and cost
            // a full-surface alpha blend on every frame; the native border and
            // visible frame are removed while the compositor's rounded clip
            // stays (see platform::clear_window_frame).
            .with_app_id("kaelis"),
        ..Default::default()
    }
}

/// A GUI build has no console, so a launch that cannot open a window has to say
/// why in a dialog; otherwise it looks like the app silently did nothing.
fn report_startup_error(details: &str) {
    eprintln!(
        "[{}] could not run Kaelis UI: {details}",
        kaelis_core::brand::LAUNCHER_NAME
    );
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
        let message = format!(
            "Kaelis could not open its window.\n\n{details}\n\n\
             Update the graphics driver, or run Kaelis outside a remote desktop session."
        );
        let title = wide(kaelis_core::brand::LAUNCHER_NAME);
        let text = wide(&message);
        // SAFETY: both buffers are NUL-terminated and live for the call.
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                text.as_ptr(),
                title.as_ptr(),
                MB_OK | MB_ICONERROR,
            );
        }
    }
}

#[cfg(windows)]
fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn fail(message: String) -> ExitCode {
    eprintln!("[{}] {message}", kaelis_core::brand::LAUNCHER_NAME);
    ExitCode::FAILURE
}

#[cfg(test)]
mod tests {
    use super::{
        Action, DEFAULT_WINDOW_SIZE, MAX_REDIRECTS, MIN_WINDOW_SIZE, parse_args,
        redirect_chain_is_allowed, renderer_attempts, restored_window_size,
    };
    use reqwest::Url;

    fn parse(arguments: &[&str]) -> Result<Action, String> {
        parse_args(arguments.iter().map(|value| (*value).to_owned()))
    }

    #[test]
    fn a_saved_window_size_is_restored_only_when_it_is_plausible() {
        assert_eq!(restored_window_size([1440.0, 900.0]), [1440.0, 900.0]);
        // A short window is a choice, not corruption: the height floor has to
        // track the window's own minimum or a resize would be undone on restart.
        assert_eq!(
            restored_window_size([900.0, MIN_WINDOW_SIZE[1]]),
            [900.0, MIN_WINDOW_SIZE[1]]
        );
        // Never resized: the compact default.
        assert_eq!(restored_window_size([0.0, 0.0]), DEFAULT_WINDOW_SIZE);
        assert_eq!(DEFAULT_WINDOW_SIZE, [960.0, 600.0]);
        // Below the window's own minimum, or nonsense from a corrupt file.
        assert_eq!(restored_window_size([320.0, 200.0]), DEFAULT_WINDOW_SIZE);
        assert_eq!(restored_window_size([900.0, 200.0]), DEFAULT_WINDOW_SIZE);
        assert_eq!(restored_window_size([99_999.0, 10.0]), DEFAULT_WINDOW_SIZE);
        assert_eq!(restored_window_size([f32::NAN, 900.0]), DEFAULT_WINDOW_SIZE);
    }

    #[test]
    fn renderer_attempts_prefer_opengl_and_allow_pinning() {
        let fallback = renderer_attempts(None);
        assert_eq!(fallback.len(), 2);
        assert!(matches!(fallback[0].0, eframe::Renderer::Glow));
        assert!(matches!(fallback[1].0, eframe::Renderer::Wgpu));
        let pinned = renderer_attempts(Some(" WGPU "));
        assert_eq!(pinned.len(), 1);
        assert!(matches!(pinned[0].0, eframe::Renderer::Wgpu));
        assert!(matches!(
            renderer_attempts(Some("opengl"))[0].0,
            eframe::Renderer::Glow
        ));
        // An unknown pin keeps the default order instead of failing to start.
        assert_eq!(renderer_attempts(Some("software")).len(), 2);
    }

    #[test]
    fn json_marks_only_machine_readable_reports() {
        assert!(matches!(
            parse(&["--list-instances", "--json"]),
            Ok(Action::ListInstances { json: true })
        ));
        assert!(matches!(
            parse(&["--status", "--json"]),
            Ok(Action::Status { json: true })
        ));
        // `--json` alone has nothing to describe and must not open the GUI by
        // accident, which would look like a working command to a script.
        assert!(parse(&["--json"]).is_err());
    }

    #[test]
    fn reports_refuse_to_mix_with_launching() {
        assert!(parse(&["--status", "--play", "fabric-1-21"]).is_err());
        assert!(parse(&["--list-instances", "--status"]).is_err());
    }

    #[test]
    fn account_commands_parse_and_stay_standalone() {
        assert!(matches!(
            parse(&["--accounts", "--json"]),
            Ok(Action::Accounts { json: true })
        ));
        assert!(matches!(
            parse(&["--use-account", "Builder"]),
            Ok(Action::UseAccount { name, json: false }) if name == "Builder"
        ));
        assert!(parse(&["--accounts", "--use-account", "Builder"]).is_err());
        assert!(parse(&["--accounts", "--list-instances"]).is_err());
        assert!(parse(&["--use-account", "Builder", "--play", "x"]).is_err());
    }

    #[test]
    fn play_without_an_explicit_name_defers_to_the_saved_account() {
        assert!(matches!(
            parse(&["--play", "fabric-1-21"]),
            Ok(Action::Play { username: None, .. })
        ));
        assert!(matches!(
            parse(&["--play", "fabric-1-21", "--offline", "Builder"]),
            Ok(Action::Play { username: Some(name), .. }) if name == "Builder"
        ));
    }

    #[test]
    fn update_checks_are_standalone_and_accept_json() {
        assert!(matches!(
            parse(&["--check-updates", "sodium", "--json"]),
            Ok(Action::CheckUpdates { json: true, .. })
        ));
        assert!(matches!(
            parse(&["--update-mods", "sodium"]),
            Ok(Action::UpdateMods { json: false, .. })
        ));
        assert!(parse(&["--check-updates", "sodium", "--play", "x"]).is_err());
        assert!(parse(&["--check-updates", "x", "--update-mods", "y"]).is_err());
    }

    #[test]
    fn duplicate_is_standalone_and_worlds_is_opt_in() {
        assert!(matches!(
            parse(&["--duplicate", "fabric-1-21"]),
            Ok(Action::Duplicate {
                saves: false,
                json: false,
                ..
            })
        ));
        assert!(matches!(
            parse(&["--duplicate", "fabric-1-21", "--with-worlds", "--json"]),
            Ok(Action::Duplicate {
                saves: true,
                json: true,
                ..
            })
        ));
        assert!(parse(&["--with-worlds"]).is_err());
        assert!(parse(&["--duplicate", "a", "--play", "b"]).is_err());
        assert!(parse(&["--duplicate", "a", "--list-instances"]).is_err());
    }

    #[test]
    fn list_versions_accepts_the_json_contract() {
        assert!(matches!(
            parse(&["--list-versions", "--json"]),
            Ok(Action::ListVersions { json: true, .. })
        ));
    }

    #[test]
    fn list_versions_hides_snapshots_until_asked() {
        assert!(matches!(
            parse(&["--list-versions"]),
            Ok(Action::ListVersions {
                show_snapshots: false,
                ..
            })
        ));
        assert!(matches!(
            parse(&["--list-versions", "--show-snapshots"]),
            Ok(Action::ListVersions {
                show_snapshots: true,
                ..
            })
        ));
        assert!(parse(&["--show-snapshots"]).is_err());
        // A filter must not ride along with a report and be ignored.
        assert!(parse(&["--status", "--show-snapshots"]).is_err());
        assert!(parse(&["--status", "--hide-snapshots"]).is_err());
        assert!(parse(&["--offline", "Builder", "--show-alpha"]).is_err());
    }

    #[test]
    fn allows_https_redirects_to_download_cdn_hosts() {
        let previous = [Url::parse("https://piston-meta.mojang.com/version.json").unwrap()];
        let next = Url::parse("https://cdn.example.net/client.jar").unwrap();
        assert!(redirect_chain_is_allowed(&next, &previous));
    }

    #[test]
    fn rejects_https_to_http_redirect_downgrade() {
        let previous = [Url::parse("https://login.microsoftonline.com/token").unwrap()];
        let next = Url::parse("http://attacker.example/token").unwrap();
        assert!(!redirect_chain_is_allowed(&next, &previous));
    }

    #[test]
    fn rejects_chains_that_started_without_https() {
        let previous = [Url::parse("http://metadata.example/manifest").unwrap()];
        let next = Url::parse("https://cdn.example.net/manifest").unwrap();
        assert!(!redirect_chain_is_allowed(&next, &previous));
    }

    #[test]
    fn caps_https_redirect_chains_at_ten_hops() {
        let next = Url::parse("https://cdn.example.net/file").unwrap();
        let at_limit = (0..MAX_REDIRECTS)
            .map(|index| Url::parse(&format!("https://cdn.example.net/{index}")).unwrap())
            .collect::<Vec<_>>();
        let over_limit = (0..=MAX_REDIRECTS)
            .map(|index| Url::parse(&format!("https://cdn.example.net/{index}")).unwrap())
            .collect::<Vec<_>>();
        assert!(redirect_chain_is_allowed(&next, &at_limit));
        assert!(!redirect_chain_is_allowed(&next, &over_limit));
    }
}
