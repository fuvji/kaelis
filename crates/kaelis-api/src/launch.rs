//! Prepare and run a Java edition client from an instance that already has
//! its Mojang version JSON, client jar, libraries, and assets installed.
//! Instance output is captured only in the bounded RAM log buffer.

use kaelis_core::{ephemeral_log::EphemeralLog, instance::Instance, jvm_flags};
use serde_json::Value;
use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};
use thiserror::Error;
use zeroize::Zeroizing;

static NATIVE_SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

#[derive(Debug, Error)]
pub enum LaunchError {
    #[error("filesystem error: {0}")]
    Io(#[from] std::io::Error),
    #[error("version metadata is invalid: {0}")]
    Json(#[from] serde_json::Error),
    #[error("native archive is invalid: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("launch preparation worker failed: {0}")]
    Join(String),
    #[error("version metadata is missing at {0}")]
    MissingVersionMetadata(String),
    #[error("client jar is missing at {0}")]
    MissingClientJar(String),
    #[error("configured Java executable is missing at {0}")]
    MissingJavaExecutable(String),
    #[error(
        "no Java runtime could be started ({0}); install Java for this instance from its menu, or set a Java path in the instance editor"
    )]
    JavaNotFound(String),
    #[error("version metadata has no main class")]
    MissingMainClass,
    #[error("classpath is too long for this operating system")]
    ClasspathTooLong,
    #[error("invalid Minecraft version id: {0}")]
    InvalidVersion(String),
    #[error("native library path is unsafe: {0}")]
    UnsafePath(String),
    #[error("quick-join address is invalid: {0}")]
    InvalidQuickJoin(String),
    #[error("{0}")]
    InstanceBusy(#[from] kaelis_core::instance_guard::InstanceGuardError),
    #[error("another launch of this instance is already running (pid {1})")]
    AlreadyRunning(String, u32),
    #[error(
        "{0} is not provisioned for this instance yet; run Install / Repair, which installs the loader before the next launch"
    )]
    LoaderNotProvisioned(String),
}

pub struct LaunchIdentity {
    pub name: String,
    pub uuid: String,
    pub access_token: Zeroizing<String>,
    pub account_type: AccountType,
}

#[derive(Debug, Clone, Copy)]
pub enum AccountType {
    Microsoft,
    Offline,
}

impl LaunchIdentity {
    pub fn offline(name: String, uuid: String) -> Self {
        Self {
            name,
            uuid,
            access_token: Zeroizing::new("0".to_owned()),
            account_type: AccountType::Offline,
        }
    }

    pub fn microsoft(name: String, uuid: String, access_token: String) -> Self {
        Self {
            name,
            uuid,
            access_token: Zeroizing::new(access_token),
            account_type: AccountType::Microsoft,
        }
    }
}

struct LaunchPlan {
    java: OsString,
    args: Vec<OsString>,
    env: Vec<(OsString, OsString)>,
    current_dir: PathBuf,
    native_dir: NativeTempDir,
    pre_launch: Option<String>,
    post_exit: Option<String>,
}

struct NativeTempDir {
    path: PathBuf,
    cleanup_on_drop: bool,
    /// A directory published into the natives cache. It must survive the end
    /// of the launch so the next start of the same version can reuse it.
    cached: bool,
}

impl NativeTempDir {
    fn create(path: PathBuf) -> Result<Self, std::io::Error> {
        std::fs::create_dir(&path)?;
        Ok(Self {
            path,
            cleanup_on_drop: true,
            cached: false,
        })
    }

    fn path(&self) -> &Path {
        &self.path
    }

    /// Use an already complete cache directory. It is never deleted by this
    /// launch, by a cancellation, or by the drop at the end of the game.
    fn reuse(path: PathBuf) -> Self {
        Self {
            path,
            cleanup_on_drop: false,
            cached: true,
        }
    }

    fn retain_for_child(&mut self) {
        // A canceled launch future must not remove DLLs while the child can use them.
        self.cleanup_on_drop = false;
    }

    fn cleanup(&mut self) {
        self.cleanup_on_drop = false;
        if !self.cached {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }
}

impl Drop for NativeTempDir {
    fn drop(&mut self) {
        if self.cleanup_on_drop {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }
}

fn platform_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "osx"
    } else {
        "linux"
    }
}

fn platform_arch() -> &'static str {
    if cfg!(target_arch = "x86_64") {
        "64"
    } else if cfg!(target_arch = "x86") {
        "32"
    } else if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "64"
    }
}

fn resolve_java_executable(instance: &Instance) -> Result<OsString, LaunchError> {
    java_or_error(
        instance.java_path.as_deref(),
        crate::runtime::resolve_java(instance),
    )
}

/// Resolve the JVM to start from the full search order, and only complain when
/// the user pointed at a Java that is no longer there *and* nothing else on the
/// machine can run the game.
///
/// The order is deliberate: a configured path wins when it is usable, its former
/// location having moved or been upgraded falls through to the instance runtime,
/// the `PATH`, and an installed JDK instead of failing a launch that the rest of
/// the machine can serve.
fn java_or_error(
    configured: Option<&Path>,
    resolved: Option<PathBuf>,
) -> Result<OsString, LaunchError> {
    if let Some(java) = resolved {
        return Ok(java.into_os_string());
    }
    match configured {
        Some(path) => Err(LaunchError::MissingJavaExecutable(
            path.display().to_string(),
        )),
        None => Ok(OsString::from(crate::runtime::java_binary_name())),
    }
}

fn matching_rule(rules: Option<&Value>, default: bool) -> bool {
    let Some(rules) = rules.and_then(Value::as_array) else {
        return default;
    };
    let mut allowed = false;
    for rule in rules {
        let os_matches = rule
            .pointer("/os/name")
            .and_then(Value::as_str)
            .is_none_or(|name| name == platform_name());
        let arch_matches = rule
            .pointer("/os/arch")
            .and_then(Value::as_str)
            .is_none_or(|arch| arch == std::env::consts::ARCH);
        let features_match = rule.get("features").is_none();
        if os_matches && arch_matches && features_match {
            allowed = rule
                .get("action")
                .and_then(Value::as_str)
                .is_some_and(|action| action == "allow");
        }
    }
    allowed
}

fn library_allowed(library: &Value) -> bool {
    matching_rule(library.get("rules"), true)
        && maven_native_classifier(library).is_none_or(maven_native_classifier_matches)
}

fn maven_native_classifier(library: &Value) -> Option<&str> {
    library
        .get("name")
        .and_then(Value::as_str)
        .and_then(|name| name.split(':').nth(3))
        .filter(|classifier| classifier.starts_with("natives-"))
}

fn maven_native_classifier_matches(classifier: &str) -> bool {
    let os_name = if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    };
    let Some(suffix) = classifier.strip_prefix(&format!("natives-{os_name}")) else {
        return false;
    };
    if suffix.is_empty() {
        return cfg!(target_arch = "x86_64");
    }
    let Some(arch) = suffix.strip_prefix('-') else {
        return false;
    };
    match std::env::consts::ARCH {
        "x86_64" => matches!(arch, "64" | "x64" | "x86_64" | "amd64"),
        "x86" => matches!(arch, "32" | "x86" | "i386"),
        "aarch64" => matches!(arch, "arm64" | "aarch64"),
        _ => false,
    }
}

/// Classpath entries named by a version document, in document order.
///
/// Forge and NeoForge expect the launcher's merged classpath: the vanilla
/// libraries followed by the loader's own. Scanning every jar in `libraries/`
/// would also put the installer's processor tools and a second ASM on it, and
/// Forge's module layer must not see those duplicates.
fn collect_version_jars(version: &Value, libraries_root: &Path, output: &mut Vec<PathBuf>) {
    let Some(libraries) = version.get("libraries").and_then(Value::as_array) else {
        return;
    };
    for library in libraries {
        if !library_allowed(library) {
            continue;
        }
        let relative = library
            .pointer("/downloads/artifact/path")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned)
            .or_else(|| {
                library
                    .get("name")
                    .and_then(Value::as_str)
                    .and_then(crate::loader::maven_path)
            });
        let Some(relative) = relative else {
            continue;
        };
        let path = libraries_root.join(relative);
        if path.is_file() {
            output.push(path);
        }
        // A modern LWJGL loads its native library from the jar when the
        // extracted copy is unavailable, so keep the classifier jar on the
        // classpath just as the whole-tree scan does for vanilla.
        if let Some(native_name) = library
            .pointer(&format!("/natives/{}", platform_name()))
            .and_then(Value::as_str)
        {
            let native_name = native_name.replace("${arch}", platform_arch());
            if let Some(native_path) = library
                .pointer(&format!("/downloads/classifiers/{native_name}/path"))
                .and_then(Value::as_str)
            {
                let path = libraries_root.join(native_path);
                if path.is_file() {
                    output.push(path);
                }
            }
        }
    }
}

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

fn fnv1a(mut hash: u64, bytes: &[u8]) -> u64 {
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

/// A stable fingerprint of a version's native set: the version document plus
/// the size and modification time of every native jar it names. A re-downloaded
/// or upgraded library gets a new key, so an old directory can never serve a
/// stale DLL.
fn native_cache_key(version: &Value, libraries_root: &Path) -> u64 {
    let mut hash = fnv1a(FNV_OFFSET, version.to_string().as_bytes());
    if let Some(libraries) = version.get("libraries").and_then(Value::as_array) {
        for library in libraries {
            let Some(relative) = native_classifier(library) else {
                continue;
            };
            hash = fnv1a(hash, relative.as_bytes());
            if let Ok(metadata) = libraries_root.join(&relative).metadata() {
                hash = fnv1a(hash, &metadata.len().to_le_bytes());
                if let Some(age) = metadata
                    .modified()
                    .ok()
                    .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                {
                    hash = fnv1a(hash, &age.as_nanos().to_le_bytes());
                }
            }
        }
    }
    hash
}

/// The natives directory for one version, reusing a complete extraction when
/// nothing it depends on has changed.
///
/// Every launch used to unzip the LWJGL, JNA, and Netty natives into a fresh
/// temporary directory, even when the jars had not moved since the previous
/// launch. Extraction now lands in a staging directory and is published with a
/// single rename, so a cancelled or failed launch never leaves a half-written
/// cache behind, and two launches that race on the same key agree on one
/// winner.
fn native_directory(
    version: &Value,
    libraries_root: &Path,
    native_root: &Path,
    sequence: u64,
) -> Result<NativeTempDir, LaunchError> {
    let cache_root = native_root.join("natives-cache");
    std::fs::create_dir_all(&cache_root)?;
    let key = native_cache_key(version, libraries_root);
    let cached = cache_root.join(format!("{key:016x}"));
    let complete = cached.join(".complete");
    if complete.is_file() {
        return Ok(NativeTempDir::reuse(cached));
    }
    let staging_path =
        cache_root.join(format!(".{key:016x}-{}-{sequence}.tmp", std::process::id()));
    // A process id can be reused after a crash, so an abandoned staging
    // directory must never block the next extraction for the same slot.
    if staging_path.exists() {
        let _ = std::fs::remove_dir_all(&staging_path);
    }
    let mut staging = NativeTempDir::create(staging_path)?;
    extract_natives(version, libraries_root, staging.path())?;
    std::fs::write(staging.path().join(".complete"), b"kaelis natives\n")?;
    match std::fs::rename(staging.path(), &cached) {
        Ok(()) => {
            staging.path = cached;
            staging.cached = true;
            staging.cleanup_on_drop = false;
            Ok(staging)
        }
        // Another launch published the same key while this one extracted.
        Err(_) if complete.is_file() => Ok(NativeTempDir::reuse(cached)),
        Err(error) => Err(LaunchError::Io(error)),
    }
}

fn native_classifier(library: &Value) -> Option<String> {
    if !library_allowed(library) {
        return None;
    }
    if let Some(native_name) = library
        .pointer(&format!("/natives/{}", platform_name()))
        .and_then(Value::as_str)
    {
        let native_name = native_name.replace("${arch}", platform_arch());
        return library
            .pointer(&format!("/downloads/classifiers/{native_name}/path"))
            .and_then(Value::as_str)
            .map(ToOwned::to_owned);
    }
    maven_native_classifier(library)?;
    library
        .pointer("/downloads/artifact/path")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
}

fn safe_archive_path(value: &str) -> Option<PathBuf> {
    if value.contains('\\') || value.contains('\0') || value.contains(':') {
        return None;
    }
    let path = Path::new(value);
    if path
        .components()
        .any(|part| !matches!(part, Component::Normal(_)))
    {
        return None;
    }
    Some(path.to_path_buf())
}

fn extract_natives(
    version: &Value,
    libraries_root: &Path,
    native_dir: &Path,
) -> Result<(), LaunchError> {
    for directory in ["jna", "lwjgl", "netty"] {
        std::fs::create_dir_all(native_dir.join(directory))?;
    }
    if let Some(libraries) = version.get("libraries").and_then(Value::as_array) {
        for library in libraries {
            let Some(relative) = native_classifier(library) else {
                continue;
            };
            let is_maven_native = maven_native_classifier(library).is_some();
            let Some(relative) = safe_archive_path(&relative) else {
                return Err(LaunchError::UnsafePath(relative));
            };
            let jar_path = libraries_root.join(relative);
            if !jar_path.is_file() {
                continue;
            }
            let mut archive = zip::ZipArchive::new(std::fs::File::open(jar_path)?)?;
            for index in 0..archive.len() {
                let mut entry = archive.by_index(index)?;
                let entry_name = entry.name()?.into_owned();
                if entry.is_dir() || entry_name.starts_with("META-INF/") {
                    continue;
                }
                if entry
                    .unix_mode()
                    .is_some_and(|mode| (mode & 0o170000) == 0o120000)
                {
                    continue;
                }
                let Some(relative) = safe_archive_path(&entry_name) else {
                    continue;
                };
                let destination = if is_maven_native {
                    let is_native_binary = relative.extension().is_some_and(|extension| {
                        matches!(
                            extension.to_string_lossy().to_ascii_lowercase().as_str(),
                            "dll" | "so" | "dylib" | "jnilib"
                        )
                    });
                    if !is_native_binary {
                        continue;
                    }
                    // Classifier natives (`natives-windows`, …) store the
                    // DLLs under `windows/x64/org/lwjgl/…` inside the jar.
                    // `java.library.path` only looks at the top level, so
                    // flatten the binaries into the natives directory.
                    native_dir.join(
                        relative
                            .file_name()
                            .ok_or_else(|| LaunchError::UnsafePath(entry_name.clone()))?,
                    )
                } else {
                    native_dir.join(relative)
                };
                if !destination.starts_with(native_dir) {
                    continue;
                }
                if let Some(parent) = destination.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                let mut file = std::fs::File::create(destination)?;
                kaelis_core::stream::copy_stream(&mut entry, &mut file)?;
            }
        }
    }
    Ok(())
}

fn argument_values(value: &Value) -> Vec<String> {
    if let Some(value) = value.as_str() {
        return vec![value.to_owned()];
    }
    let Some(object) = value.as_object() else {
        return Vec::new();
    };
    if !matching_rule(object.get("rules"), false) {
        return Vec::new();
    }
    match object.get("value") {
        Some(Value::String(value)) => vec![value.clone()],
        Some(Value::Array(values)) => values
            .iter()
            .filter_map(Value::as_str)
            .map(ToOwned::to_owned)
            .collect(),
        _ => Vec::new(),
    }
}

fn expand(value: &str, placeholders: &[(String, String)]) -> String {
    placeholders
        .iter()
        .fold(value.to_owned(), |text, (key, value)| {
            text.replace(&format!("${{{key}}}"), value)
        })
}

fn prepare_launch_plan(
    instance: &Instance,
    identity: &LaunchIdentity,
) -> Result<LaunchPlan, LaunchError> {
    // Minecraft's own online telemetry is switched off on every plan, so a
    // hand-edited `true` or a pack that shipped one is corrected before the
    // game can read it. Best-effort: an unwritable options file must not stop
    // a launch.
    let _ = kaelis_core::telemetry::enforce_disabled(&instance.root);
    let valid_version = !instance.mc_version.is_empty()
        && instance.mc_version.len() <= 64
        && instance
            .mc_version
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'));
    if !valid_version {
        return Err(LaunchError::InvalidVersion(instance.mc_version.clone()));
    }
    let version_dir = instance.root.join("versions").join(&instance.mc_version);
    let version_json_path = version_dir.join(format!("{}.json", instance.mc_version));
    let version: Value = if version_json_path.is_file() {
        serde_json::from_slice(&std::fs::read(&version_json_path)?)?
    } else {
        return Err(LaunchError::MissingVersionMetadata(
            version_json_path.display().to_string(),
        ));
    };
    let client_jar = version_dir.join(format!("{}.jar", instance.mc_version));
    if !client_jar.is_file() {
        return Err(LaunchError::MissingClientJar(
            client_jar.display().to_string(),
        ));
    }
    // A provisioned Fabric-family loader (Fabric or Quilt) replaces the
    // vanilla main class and adds its own JVM arguments.
    let loader_install =
        crate::loader::load_for(&instance.root, &instance.mc_version, &instance.loader);
    // Launching vanilla under a modded label would look successful while every
    // mod silently stayed unloaded, so refuse it with an actionable message.
    let loader_name = instance.loader.trim().to_ascii_lowercase();
    if !loader_name.is_empty() && loader_name != "vanilla" && loader_install.is_none() {
        return Err(LaunchError::LoaderNotProvisioned(instance.loader.clone()));
    }
    let main_class = loader_install
        .as_ref()
        .map(|install| install.main_class.as_str())
        .or_else(|| version.get("mainClass").and_then(Value::as_str))
        .ok_or(LaunchError::MissingMainClass)?;
    let java = resolve_java_executable(instance)?;
    let assets_dir = instance.root.join("assets");
    let libraries_root = instance.root.join("libraries");
    let asset_index = version
        .pointer("/assetIndex/id")
        .and_then(Value::as_str)
        .unwrap_or(&instance.mc_version);
    let native_root = kaelis_core::sweeper::temp_root();
    std::fs::create_dir_all(&native_root)?;
    let sequence = NATIVE_SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let native_dir = native_directory(&version, &libraries_root, &native_root, sequence)?;

    // Every launch gets the classpath its own version document names, then the
    // loader's own libraries, in that order. Scanning the whole `libraries/`
    // tree used to put a previous version's jars on the classpath after an
    // instance changed Minecraft version: the old ASM or datafixer classes
    // sorted first and the game died with NoSuchMethodError. The manifest list
    // is also much shorter, so building the command line reads fewer folders.
    let loader_is_forge = loader_install.as_ref().is_some_and(|install| {
        matches!(
            install.loader.to_ascii_lowercase().as_str(),
            "forge" | "neoforge"
        )
    });
    let mut jars = Vec::new();
    collect_version_jars(&version, &libraries_root, &mut jars);
    if let Some(install) = &loader_install {
        for relative in &install.library_paths {
            let path = libraries_root.join(relative);
            if path.is_file() {
                jars.push(path);
            }
        }
        // Modern Forge loads its patched client jar through
        // `-DlibraryDirectory`; adding the vanilla client jar as well would
        // put two copies of the game classes on the classpath.
        let bootstraplauncher = loader_is_forge && install.main_class.contains("bootstraplauncher");
        if !bootstraplauncher {
            jars.push(client_jar);
        }
    } else {
        jars.push(client_jar);
    }
    // The manifest order is the order the game expects; a loader may repeat a
    // library, so keep the first name of each path and drop the rest.
    let mut seen = std::collections::HashSet::with_capacity(jars.len());
    jars.retain(|path| seen.insert(path.clone()));
    let classpath = std::env::join_paths(&jars).map_err(|_| LaunchError::ClasspathTooLong)?;
    let classpath_string = classpath.to_string_lossy().into_owned();
    let user_type = match identity.account_type {
        AccountType::Microsoft => "msa",
        AccountType::Offline => "legacy",
    };
    let auth_uuid = identity.uuid.replace('-', "");
    let version_type = version
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or("release");
    let classpath_separator = if cfg!(windows) { ";" } else { ":" };
    let placeholders = [
        ("auth_player_name".to_owned(), identity.name.clone()),
        ("version_name".to_owned(), instance.mc_version.clone()),
        (
            "game_directory".to_owned(),
            instance.root.to_string_lossy().into_owned(),
        ),
        (
            "assets_root".to_owned(),
            assets_dir.to_string_lossy().into_owned(),
        ),
        ("assets_index_name".to_owned(), asset_index.to_owned()),
        ("auth_uuid".to_owned(), auth_uuid.clone()),
        (
            "auth_access_token".to_owned(),
            identity.access_token.as_str().to_owned(),
        ),
        ("user_type".to_owned(), user_type.to_owned()),
        ("version_type".to_owned(), version_type.to_owned()),
        (
            "natives_directory".to_owned(),
            native_dir.path().to_string_lossy().into_owned(),
        ),
        ("launcher_name".to_owned(), "Kaelis".to_owned()),
        (
            "launcher_version".to_owned(),
            env!("CARGO_PKG_VERSION").to_owned(),
        ),
        ("classpath".to_owned(), classpath_string.clone()),
        (
            "classpath_separator".to_owned(),
            classpath_separator.to_owned(),
        ),
        // Forge and NeoForge reference their module path through this
        // placeholder; leaving it unexpanded makes the JVM reject `-p`.
        (
            "library_directory".to_owned(),
            libraries_root.to_string_lossy().into_owned(),
        ),
        ("user_properties".to_owned(), "{}".to_owned()),
        ("clientid".to_owned(), String::new()),
        ("auth_xuid".to_owned(), String::new()),
    ];

    let mut args =
        jvm_flags::default_flags_with_min(instance.ram_mb, instance.min_ram_mb.unwrap_or(512))
            .into_iter()
            .map(OsString::from)
            .collect::<Vec<_>>();
    let jvm_arguments = version.pointer("/arguments/jvm").and_then(Value::as_array);
    if let Some(jvm_arguments) = jvm_arguments {
        args.extend(
            jvm_arguments
                .iter()
                .flat_map(argument_values)
                .map(|value| OsString::from(expand(&value, &placeholders))),
        );
    } else {
        args.push(OsString::from(format!(
            "-Djava.library.path={}",
            native_dir.path().display()
        )));
        args.push(OsString::from("-cp"));
        args.push(classpath);
    }
    if let Some(install) = &loader_install {
        // The profile keeps `${library_directory}` and `${classpath_separator}`
        // unexpanded; the JVM would reject `-p` otherwise.
        args.extend(
            install
                .jvm_arguments
                .iter()
                .map(|value| OsString::from(expand(value, &placeholders))),
        );
    }
    args.extend(instance.jvm_args.iter().cloned().map(OsString::from));
    args.push(OsString::from(main_class));

    if let Some(game_arguments) = version.pointer("/arguments/game").and_then(Value::as_array) {
        args.extend(
            game_arguments
                .iter()
                .flat_map(argument_values)
                .map(|value| OsString::from(expand(&value, &placeholders))),
        );
    } else if let Some(legacy_arguments) = version.get("minecraftArguments").and_then(Value::as_str)
    {
        args.extend(
            legacy_arguments
                .split_whitespace()
                .map(|value| OsString::from(expand(value, &placeholders))),
        );
    } else {
        args.extend([
            OsString::from("--username"),
            OsString::from(&identity.name),
            OsString::from("--version"),
            OsString::from(&instance.mc_version),
            OsString::from("--gameDir"),
            instance.root.as_os_str().to_owned(),
            OsString::from("--assetsDir"),
            assets_dir.into_os_string(),
            OsString::from("--assetIndex"),
            OsString::from(asset_index),
            OsString::from("--uuid"),
            OsString::from(&auth_uuid),
            OsString::from("--accessToken"),
            OsString::from(identity.access_token.as_str()),
            OsString::from("--userType"),
            OsString::from(user_type),
            OsString::from("--versionType"),
            OsString::from(version_type),
        ]);
    }
    if let Some(install) = &loader_install {
        args.extend(
            install
                .game_arguments
                .iter()
                .map(|value| OsString::from(expand(value, &placeholders))),
        );
    }
    args.extend(
        window_and_join_args(instance)?
            .into_iter()
            .map(OsString::from),
    );
    args.extend(instance.game_args.iter().cloned().map(OsString::from));
    let hook = |value: &Option<String>| {
        value
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    };
    Ok(LaunchPlan {
        java,
        args,
        env: parse_environment(&instance.env),
        current_dir: instance.root.clone(),
        native_dir,
        pre_launch: hook(&instance.pre_launch_command),
        post_exit: hook(&instance.post_exit_command),
    })
}

/// Build the window and quick-join arguments from instance properties. Modern
/// clients (1.20+) use quick-play; older clients use the legacy server/port
/// pair. Values are rejected rather than passed through when they contain
/// characters that could split into extra JVM arguments.
fn window_and_join_args(instance: &Instance) -> Result<Vec<String>, LaunchError> {
    let mut args = Vec::new();
    if let (Some(width), Some(height)) = (instance.window_width, instance.window_height)
        && (320..=16_384).contains(&width)
        && (240..=16_384).contains(&height)
    {
        args.push("--width".to_owned());
        args.push(width.to_string());
        args.push("--height".to_owned());
        args.push(height.to_string());
    }
    if instance.fullscreen {
        args.push("--fullscreen".to_owned());
    }
    let Some(address) = instance
        .quick_join
        .as_deref()
        .map(str::trim)
        .filter(|address| !address.is_empty())
    else {
        return Ok(args);
    };
    if address.chars().any(|character| {
        character.is_whitespace() || character.is_control() || matches!(character, '/' | '\\')
    }) {
        return Err(LaunchError::InvalidQuickJoin(address.to_owned()));
    }
    let (host, port) = split_host_port(address)
        .ok_or_else(|| LaunchError::InvalidQuickJoin(address.to_owned()))?;
    if host.is_empty() {
        return Err(LaunchError::InvalidQuickJoin(address.to_owned()));
    }
    if modern_quick_play(&instance.mc_version) {
        args.push("--quickPlayMultiplayer".to_owned());
        args.push(if port.is_some() {
            address.to_owned()
        } else {
            format!("{host}:25565")
        });
    } else {
        args.push("--server".to_owned());
        args.push(host.to_owned());
        if let Some(port) = port {
            args.push("--port".to_owned());
            args.push(port.to_owned());
        }
    }
    Ok(args)
}

fn split_host_port(address: &str) -> Option<(&str, Option<&str>)> {
    if let Some(rest) = address.strip_prefix('[') {
        let (host, tail) = rest.split_once(']')?;
        if host.is_empty() {
            return None;
        }
        if tail.is_empty() {
            return Some((address, None));
        }
        let port = tail.strip_prefix(':')?;
        return valid_port(port).then_some((address, Some(port)));
    }
    match address.rsplit_once(':') {
        Some((host, port)) if valid_port(port) => Some((host, Some(port))),
        Some(_) => None,
        None => Some((address, None)),
    }
}

fn valid_port(port: &str) -> bool {
    port.parse::<u16>().is_ok_and(|port| port != 0)
}

fn modern_quick_play(version: &str) -> bool {
    let mut parts = version
        .split('.')
        .filter_map(|part| part.parse::<u32>().ok());
    match (parts.next(), parts.next()) {
        (Some(1), Some(minor)) => minor >= 20,
        (Some(major), _) if major > 1 => true,
        _ => version
            .bytes()
            .next()
            .is_some_and(|byte| byte.is_ascii_digit()),
    }
}

/// Run a Prism-style pre/post command through the platform shell. Failures and
/// output are written to the bounded in-memory log and never block a launch.
async fn run_hook(
    command: &str,
    cwd: &Path,
    env: &[(OsString, OsString)],
    log: &EphemeralLog,
    label: &str,
) {
    let max_lines = 40;
    let mut process = if cfg!(windows) {
        let mut process = tokio::process::Command::new("cmd");
        process.args(["/C", command]);
        process
    } else {
        let mut process = tokio::process::Command::new("sh");
        process.args(["-c", command]);
        process
    };
    process
        .current_dir(cwd)
        .envs(env.iter().cloned())
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        process.as_std_mut().creation_flags(0x08000000);
    }
    let output =
        match tokio::time::timeout(std::time::Duration::from_secs(120), process.output()).await {
            Ok(Ok(output)) => output,
            Ok(Err(error)) => {
                log.push(format!("[{label}] could not start command: {error}"));
                return;
            }
            Err(_) => {
                log.push(format!("[{label}] command timed out after 120 seconds"));
                return;
            }
        };
    for stream in [&output.stdout, &output.stderr] {
        for line in String::from_utf8_lossy(stream).lines().take(max_lines) {
            log.push(format!("[{label}] {line}"));
        }
    }
    if !output.status.success() {
        log.push(format!("[{label}] command exited with {}", output.status));
    }
}

/// Turn `KEY=VALUE` lines into process environment entries. Malformed or
/// empty names are ignored so old metadata cannot make a launch fail.
fn parse_environment(entries: &[String]) -> Vec<(OsString, OsString)> {
    entries
        .iter()
        .filter_map(|entry| {
            let (key, value) = entry.split_once('=')?;
            let key = key.trim();
            if key.is_empty() || key.contains(['\0', '=']) || value.contains('\0') {
                return None;
            }
            Some((OsString::from(key), OsString::from(value.trim())))
        })
        .collect()
}

async fn capture<R>(mut reader: R, log: EphemeralLog, stream_name: &'static str)
where
    R: tokio::io::AsyncRead + Unpin,
{
    use tokio::io::AsyncReadExt;
    const CHUNK: usize = 4096;
    const MAX_LINE: usize = 16 * 1024;
    let mut bytes = [0_u8; CHUNK];
    let mut line = Vec::with_capacity(CHUNK);
    let mut truncated = false;
    loop {
        let count = match reader.read(&mut bytes).await {
            Ok(0) | Err(_) => break,
            Ok(count) => count,
        };
        for byte in &bytes[..count] {
            if *byte == b'\n' {
                if line.last() == Some(&b'\r') {
                    line.pop();
                }
                let suffix = if truncated {
                    "… [line truncated]"
                } else {
                    ""
                };
                log.push(format!(
                    "[{stream_name}] {}{suffix}",
                    String::from_utf8_lossy(&line)
                ));
                line.clear();
                truncated = false;
            } else if line.len() < MAX_LINE {
                line.push(*byte);
            } else {
                truncated = true;
            }
        }
    }
    if !line.is_empty() {
        log.push(format!(
            "[{stream_name}] {}{}",
            String::from_utf8_lossy(&line),
            if truncated {
                "… [line truncated]"
            } else {
                ""
            }
        ));
    }
}

/// A request to end a running JVM.
///
/// The launcher keeps the sender; the launch future selects on the receiver
/// while the game runs. A stop therefore ends the process from inside the
/// same task that owns it, with no signal handler, no polling, and no second
/// process to start.
pub type StopSignal = tokio::sync::watch::Receiver<bool>;

/// Wait for a child to exit, or kill it the moment the launcher asks.
///
/// `start_kill` is not a graceful shutdown, and that is deliberate: Quit in a
/// launcher means "end this now". A signal that arrived before the JVM even
/// started is honoured immediately, and a launcher that drops its half of the
/// channel leaves the game running rather than killing it behind the user's
/// back.
async fn wait_for_exit(
    child: &mut tokio::process::Child,
    stop: Option<StopSignal>,
) -> std::io::Result<std::process::ExitStatus> {
    let Some(mut stop) = stop else {
        return child.wait().await;
    };
    if *stop.borrow() {
        let _ = child.start_kill();
        return child.wait().await;
    }
    tokio::select! {
        status = child.wait() => status,
        _ = wait_for_stop(&mut stop) => {
            let _ = child.start_kill();
            child.wait().await
        }
    }
}

/// Resolve only when the sender sets the flag. A closed channel means the
/// launcher is gone; that is not a stop request, so the wait never resolves.
async fn wait_for_stop(stop: &mut StopSignal) {
    loop {
        if *stop.borrow() {
            return;
        }
        if stop.changed().await.is_err() {
            std::future::pending::<()>().await;
        }
    }
}

/// Launch a preinstalled Java instance. `on_spawn` runs after the JVM process
/// is created, allowing the UI to freeze and move to its tray state; it receives
/// the new process id so the caller can report which game owns a window. An
/// optional `stop` handle ends the JVM the moment the launcher sends it.
pub async fn run_instance<F>(
    instance: Instance,
    identity: LaunchIdentity,
    log: EphemeralLog,
    on_spawn: F,
    stop: Option<StopSignal>,
) -> Result<std::process::ExitStatus, LaunchError>
where
    F: FnOnce(u32) + Send + 'static,
{
    let instance_id = instance.id.clone();
    // A launcher restart releases the named guard while the game keeps
    // running. The durable record is the surviving claim, so a second start
    // after a crash is refused instead of opening the same world twice.
    if let Some(existing) = kaelis_core::running::find(&instance_id) {
        return Err(LaunchError::AlreadyRunning(instance_id, existing.pid));
    }
    // One instance, one JVM. Different instances are independent, so the lock
    // is per instance rather than per launcher.
    let _guard = kaelis_core::instance_guard::InstanceGuard::claim(&instance.id)?;
    let mut plan = tokio::task::spawn_blocking(move || prepare_launch_plan(&instance, &identity))
        .await
        .map_err(|error| LaunchError::Join(error.to_string()))??;

    if let Some(hook) = plan.pre_launch.as_deref() {
        run_hook(hook, &plan.current_dir, &plan.env, &log, "pre-launch").await;
    }

    let mut command = tokio::process::Command::new(&plan.java);
    command
        .args(&plan.args)
        .envs(plan.env.iter().cloned())
        .current_dir(&plan.current_dir)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .stdin(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.as_std_mut().creation_flags(0x08000000);
    }
    // A missing `java` on PATH surfaces here on machines without a system JDK.
    // Name the real problem instead of the raw "program not found" io error.
    let mut child = command.spawn().map_err(|error| match error.kind() {
        std::io::ErrorKind::NotFound => {
            LaunchError::JavaNotFound(plan.java.to_string_lossy().into_owned())
        }
        _ => LaunchError::Io(error),
    })?;
    plan.native_dir.retain_for_child();
    // Raise the JVM once, right after spawn, and never touch it again: the
    // priority class survives for the life of the process, so a game stays at
    // Above normal while it loads, plays, and even while it is alt-tabbed.
    // Above normal is less likely to starve the shell, audio or input threads
    // than Realtime or High. The same call opts the process out of EcoQoS so a
    // backgrounded game keeps the fast cores.
    let pid = child.id().unwrap_or_default();
    let _priority = crate::power::promote(pid);
    // Hold a 0.5 ms scheduler tick for exactly as long as the game lives. Both
    // guards drop on every return path, including a crash or a stop request.
    let _latency = crate::power::lock_timer_resolution();
    // Publish the pid and its creation time before the game is visible, so a
    // launcher that dies right now still leaves a recoverable record. The
    // guard deletes it on every return path.
    let _running = (pid != 0).then(|| kaelis_core::running::mark(&instance_id, pid));
    on_spawn(pid);

    let stdout_task = child
        .stdout
        .take()
        .map(|stdout| tokio::spawn(capture(stdout, log.clone(), "stdout")));
    let stderr_task = child
        .stderr
        .take()
        .map(|stderr| tokio::spawn(capture(stderr, log.clone(), "stderr")));
    let status = wait_for_exit(&mut child, stop).await;
    if let Some(task) = stdout_task {
        let _ = task.await;
    }
    if let Some(task) = stderr_task {
        let _ = task.await;
    }
    let exit = status?;
    // A post-exit hook can take up to two minutes; run it beside the return so
    // the launcher window comes back the instant the game process is gone.
    if let Some(hook) = plan.post_exit.take() {
        let cwd = plan.current_dir.clone();
        let env = plan.env.clone();
        let hook_log = log.clone();
        tokio::spawn(async move {
            run_hook(&hook, &cwd, &env, &hook_log, "post-exit").await;
        });
    }
    plan.native_dir.cleanup();
    Ok(exit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    static TEST_SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

    fn test_instance() -> Instance {
        Instance::new(
            "java-test",
            "Java test",
            "1.21.1",
            "vanilla",
            PathBuf::from("instance"),
        )
    }

    /// A real child that stays alive far longer than any test should wait.
    fn long_running_child() -> tokio::process::Child {
        #[cfg(windows)]
        let mut command = {
            let mut command = tokio::process::Command::new("cmd");
            command.args(["/C", "ping -n 30 127.0.0.1 >NUL"]);
            command
        };
        #[cfg(not(windows))]
        let mut command = {
            let mut command = tokio::process::Command::new("sleep");
            command.arg("30");
            command
        };
        command
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        command.spawn().expect("a long-running child starts")
    }

    /// A record from an earlier launcher must block a second JVM even though
    /// the per-instance OS guard died with that launcher.
    #[tokio::test]
    async fn a_recorded_game_blocks_a_second_launch() {
        let mut instance = test_instance();
        instance.id = format!("launch-running-probe-{}", std::process::id());
        let maybe_mark = kaelis_core::running::mark(&instance.id, std::process::id());
        let identity = LaunchIdentity::offline(
            "Probe".to_owned(),
            "00000000-0000-0000-0000-000000000000".to_owned(),
        );
        let error = run_instance(
            instance.clone(),
            identity,
            EphemeralLog::new(1024),
            |_| {},
            None,
        )
        .await
        .expect_err("a running game must refuse the second start");
        match error {
            LaunchError::AlreadyRunning(id, pid) => {
                assert_eq!(id, instance.id);
                assert_eq!(pid, std::process::id());
            }
            other => panic!("unexpected error: {other}"),
        }
        drop(maybe_mark);
        assert!(kaelis_core::running::find(&instance.id).is_none());
    }

    /// A real child that exits successfully on its own shortly.
    fn short_lived_child() -> tokio::process::Child {
        #[cfg(windows)]
        let mut command = {
            let mut command = tokio::process::Command::new("cmd");
            command.args(["/C", "ping -n 2 127.0.0.1 >NUL"]);
            command
        };
        #[cfg(not(windows))]
        let mut command = {
            let mut command = tokio::process::Command::new("sleep");
            command.arg("0.4");
            command
        };
        command
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        command.spawn().expect("a short-lived child starts")
    }

    #[tokio::test]
    async fn a_stop_request_ends_the_game_in_the_same_tick() {
        let mut child = long_running_child();
        let (stop, receiver) = tokio::sync::watch::channel(false);
        // Quit may land before the JVM is spawned; the flag must still apply.
        stop.send(true).expect("receiver alive");
        let started = std::time::Instant::now();
        let status = wait_for_exit(&mut child, Some(receiver))
            .await
            .expect("wait completes");
        assert!(!status.success(), "a stopped game did not succeed");
        assert!(
            started.elapsed() < std::time::Duration::from_secs(5),
            "stop waited for the game: {:?}",
            started.elapsed()
        );
    }

    #[tokio::test]
    async fn a_closed_launcher_leaves_the_game_running() {
        let mut child = short_lived_child();
        let (stop, receiver) = tokio::sync::watch::channel(false);
        // The launcher exiting must not be mistaken for a Quit request.
        drop(stop);
        let status = wait_for_exit(&mut child, Some(receiver))
            .await
            .expect("wait completes");
        assert!(status.success(), "the game was killed by a closed channel");
    }

    #[test]
    fn environment_entries_are_parsed_and_malformed_lines_ignored() {
        let entries = vec![
            "KAELIS_TEST=1".to_owned(),
            "SPACED = value=with=equals".to_owned(),
            "NO_VALUE".to_owned(),
            "=missing".to_owned(),
            "BAD\0KEY=value".to_owned(),
        ];
        let parsed = parse_environment(&entries);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].0, std::ffi::OsString::from("KAELIS_TEST"));
        assert_eq!(parsed[0].1, std::ffi::OsString::from("1"));
        assert_eq!(parsed[1].0, std::ffi::OsString::from("SPACED"));
        assert_eq!(parsed[1].1, std::ffi::OsString::from("value=with=equals"));
    }

    #[test]
    fn window_and_quick_join_arguments_are_wired() {
        let mut instance = test_instance();
        instance.mc_version = "1.21.1".to_owned();
        instance.window_width = Some(1280);
        instance.window_height = Some(720);
        instance.fullscreen = true;
        instance.quick_join = Some("play.example.net".to_owned());
        let args = window_and_join_args(&instance).unwrap();
        assert!(args.windows(2).any(|pair| pair == ["--width", "1280"]));
        assert!(args.windows(2).any(|pair| pair == ["--height", "720"]));
        assert!(args.iter().any(|arg| arg == "--fullscreen"));
        assert!(
            args.windows(2)
                .any(|pair| pair == ["--quickPlayMultiplayer", "play.example.net:25565"])
        );
        instance.mc_version = "1.19.4".to_owned();
        let args = window_and_join_args(&instance).unwrap();
        assert!(
            args.windows(2)
                .any(|pair| pair == ["--server", "play.example.net"])
        );
    }

    #[test]
    fn malformed_quick_join_is_rejected() {
        let mut instance = test_instance();
        instance.quick_join = Some("two words".to_owned());
        assert!(matches!(
            window_and_join_args(&instance),
            Err(LaunchError::InvalidQuickJoin(_))
        ));
        instance.quick_join = Some("host:99999".to_owned());
        assert!(matches!(
            window_and_join_args(&instance),
            Err(LaunchError::InvalidQuickJoin(_))
        ));
    }

    #[test]
    fn configured_java_executable_is_selected() {
        let path = std::env::temp_dir().join(format!(
            "kaelis-java-selection-{}-{}.exe",
            std::process::id(),
            TEST_SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        crate::runtime::write_java_stub(&path).unwrap();
        let mut instance = test_instance();
        instance.java_path = Some(path.clone());
        let result = resolve_java_executable(&instance);
        let _ = std::fs::remove_file(&path);
        assert_eq!(result.unwrap(), path.as_os_str());
    }

    #[test]
    fn configured_jdk_home_resolves_to_its_java_binary() {
        let home = std::env::temp_dir().join(format!(
            "kaelis-jdk-home-{}-{}",
            std::process::id(),
            TEST_SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let bin = home.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let java = bin.join(crate::runtime::java_binary_name());
        crate::runtime::write_java_stub(&java).unwrap();
        let mut instance = test_instance();
        instance.java_path = Some(home.clone());

        let resolved = resolve_java_executable(&instance).unwrap();

        let _ = std::fs::remove_dir_all(&home);
        assert_eq!(resolved, java.into_os_string());
    }

    #[test]
    fn an_unconfigured_instance_uses_its_managed_runtime_not_path_java() {
        let root = std::env::temp_dir().join(format!(
            "kaelis-managed-launch-{}-{}",
            std::process::id(),
            TEST_SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let bin = root
            .join("runtime")
            .join("java-runtime-delta")
            .join("21.0.5")
            .join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let java = bin.join(crate::runtime::java_binary_name());
        crate::runtime::write_java_stub(&java).unwrap();
        let mut instance = test_instance();
        instance.root = root.clone();

        let resolved = resolve_java_executable(&instance).unwrap();

        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(resolved, java.into_os_string());
    }

    #[test]
    fn a_vanished_configured_java_falls_back_before_it_complains() {
        let configured = std::env::temp_dir().join("kaelis-missing-java.exe");
        // Nothing else on the machine can run the game: the configured path is
        // named in the error instead of a vague spawn failure.
        assert!(matches!(
            java_or_error(Some(&configured), None),
            Err(LaunchError::MissingJavaExecutable(_))
        ));
        // A managed runtime, PATH java, or an installed JDK serves the launch
        // even though the configured path is gone.
        let fallback = std::env::temp_dir().join("kaelis-java.exe");
        assert_eq!(
            java_or_error(Some(&configured), Some(fallback.clone())).unwrap(),
            fallback.into_os_string()
        );
        // No configured path and no discovery: the bare name defers to PATH,
        // which is exactly what this launcher did before managed runtimes.
        assert_eq!(
            java_or_error(None, None).unwrap(),
            OsString::from(crate::runtime::java_binary_name())
        );
    }

    #[test]
    fn an_unconfigured_instance_agrees_with_the_readiness_check() {
        let instance = test_instance();
        // No managed runtime lives under this scratch root, so the launcher
        // uses whatever the host has: a `java` on the PATH or an installed JDK.
        // The bare name is the last resort and is covered by the fallback test
        // above. What matters here is that a launch starts exactly the JVM the
        // readiness check found; the two used to disagree on a stale path.
        match crate::runtime::resolve_java(&instance) {
            Some(java) => assert_eq!(
                resolve_java_executable(&instance).unwrap(),
                java.into_os_string()
            ),
            None => assert_eq!(
                resolve_java_executable(&instance).unwrap(),
                OsString::from(crate::runtime::java_binary_name())
            ),
        }
    }

    #[test]
    fn native_cache_key_tracks_the_versions_native_jars() {
        let root = std::env::temp_dir().join(format!(
            "kaelis-native-key-{}-{}",
            std::process::id(),
            TEST_SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        // The classifier is filtered by the host platform, so the fixture must
        // name the host's own natives or the library never reaches the key.
        let os = if cfg!(target_os = "windows") {
            "windows"
        } else if cfg!(target_os = "macos") {
            "macos"
        } else {
            "linux"
        };
        let arch = if cfg!(target_arch = "aarch64") {
            "-arm64"
        } else if cfg!(target_arch = "x86") {
            "-32"
        } else {
            ""
        };
        let classifier = format!("natives-{os}{arch}");
        let relative = format!("org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3-{classifier}.jar");
        let jar = root.join(&relative);
        std::fs::create_dir_all(jar.parent().unwrap()).unwrap();
        std::fs::write(&jar, b"one").unwrap();
        let version = serde_json::json!({
            "libraries": [{
                "name": format!("org.lwjgl:lwjgl:3.3.3:{classifier}"),
                "downloads": { "artifact": { "path": relative.clone() } }
            }]
        });
        let first = native_cache_key(&version, &root);
        std::fs::write(&jar, b"a different jar").unwrap();
        let second = native_cache_key(&version, &root);
        assert_ne!(first, second, "a changed native jar kept the same key");
        assert_eq!(
            native_cache_key(&version, &root),
            second,
            "the key is not stable between calls"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_cached_natives_directory_survives_cleanup() {
        let path = std::env::temp_dir().join(format!(
            "kaelis-native-cache-{}-{}",
            std::process::id(),
            TEST_SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join("lwjgl.dll"), b"native").unwrap();
        {
            let mut directory = NativeTempDir::reuse(path.clone());
            directory.cleanup();
        }
        assert!(
            path.join("lwjgl.dll").is_file(),
            "a reusable cache was deleted after the game exited"
        );
        let _ = std::fs::remove_dir_all(&path);
    }

    #[test]
    fn native_temp_directory_is_removed_when_launch_preparation_fails() {
        let path = std::env::temp_dir().join(format!(
            "kaelis-native-cleanup-{}-{}",
            std::process::id(),
            TEST_SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        {
            let directory = NativeTempDir::create(path.clone()).unwrap();
            std::fs::write(directory.path().join("partial.dll"), b"partial").unwrap();
        }
        assert!(!path.exists());
    }

    #[test]
    fn native_temp_directory_survives_task_cancellation_after_spawn() {
        let path = std::env::temp_dir().join(format!(
            "kaelis-native-retained-{}-{}",
            std::process::id(),
            TEST_SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let mut directory = NativeTempDir::create(path.clone()).unwrap();
        directory.retain_for_child();
        drop(directory);
        assert!(path.is_dir());
        std::fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn extracts_explicit_maven_native_artifacts_for_the_current_platform() {
        let library = serde_json::json!({
            "name": "org.lwjgl:lwjgl:3.4.3:natives-windows",
            "rules": [{"action":"allow","os":{"name":"windows"}}],
            "downloads": {"artifact": {
                "path": "org/lwjgl/lwjgl/3.4.3/lwjgl-3.4.3-natives-windows.jar"
            }}
        });
        let expected = if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
            Some("org/lwjgl/lwjgl/3.4.3/lwjgl-3.4.3-natives-windows.jar")
        } else {
            None
        };
        assert_eq!(native_classifier(&library).as_deref(), expected);
    }

    #[test]
    fn extracts_maven_native_binaries_into_the_java_library_path() {
        if !cfg!(all(target_os = "windows", target_arch = "x86_64")) {
            return;
        }

        let sequence = TEST_SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "kaelis-native-extraction-{}-{sequence}",
            std::process::id()
        ));
        let libraries_root = root.join("libraries");
        let native_dir = root.join("natives");
        let relative = PathBuf::from("org/lwjgl/lwjgl/3.4.3/lwjgl-3.4.3-natives-windows.jar");
        let jar_path = libraries_root.join(&relative);
        std::fs::create_dir_all(jar_path.parent().unwrap()).unwrap();
        let file = std::fs::File::create(&jar_path).unwrap();
        let mut archive = zip::ZipWriter::new(file);
        archive
            .start_file(
                "windows/x64/org/lwjgl/lwjgl.dll",
                zip::write::SimpleFileOptions::default(),
            )
            .unwrap();
        archive.write_all(b"native library fixture").unwrap();
        archive
            .start_file(
                "META-INF/windows/x64/org/lwjgl/lwjgl.dll.sha1",
                zip::write::SimpleFileOptions::default(),
            )
            .unwrap();
        archive.write_all(b"metadata fixture").unwrap();
        archive.finish().unwrap();

        let version = serde_json::json!({
            "libraries": [{
                "name": "org.lwjgl:lwjgl:3.4.3:natives-windows",
                "rules": [{"action": "allow", "os": {"name": "windows"}}],
                "downloads": {"artifact": {"path": relative}}
            }]
        });
        extract_natives(&version, &libraries_root, &native_dir).unwrap();

        // Flattened into the directory passed as `-Djava.library.path`; LWJGL
        // loads `lwjgl.dll` from there, not from a nested `java/` folder.
        assert_eq!(
            std::fs::read(native_dir.join("lwjgl.dll")).unwrap(),
            b"native library fixture"
        );
        assert!(!native_dir.join("lwjgl.dll.sha1").exists());
        assert!(!native_dir.join("java/lwjgl.dll").exists());
        assert!(native_dir.join("jna").is_dir());
        assert!(native_dir.join("lwjgl").is_dir());
        assert!(native_dir.join("netty").is_dir());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_modded_instance_without_its_loader_is_refused() {
        let sequence = TEST_SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "kaelis-unprovisioned-loader-{}-{sequence}",
            std::process::id()
        ));
        let version_dir = root.join("versions/1.21.1");
        std::fs::create_dir_all(&version_dir).unwrap();
        std::fs::write(
            version_dir.join("1.21.1.json"),
            br#"{"id":"1.21.1","mainClass":"net.minecraft.client.main.Main","libraries":[]}"#,
        )
        .unwrap();
        std::fs::write(version_dir.join("1.21.1.jar"), b"jar").unwrap();
        let instance = Instance::new(
            "forge-probe",
            "Forge probe",
            "1.21.1",
            "forge",
            root.clone(),
        );
        let identity = LaunchIdentity::offline("Tester".to_owned(), "uuid".to_owned());

        let result = prepare_launch_plan(&instance, &identity);

        let _ = std::fs::remove_dir_all(&root);
        assert!(
            matches!(result, Err(LaunchError::LoaderNotProvisioned(ref loader)) if loader == "forge"),
            "a modded launch must not silently fall back to vanilla"
        );
    }

    #[test]
    fn natives_jars_stay_on_the_classpath() {
        // The version document names both the API jar and the classifier jar
        // that carries the native libraries. Both must stay on the classpath:
        // since LWJGL 3.3 the natives load from their jar when
        // `java.library.path` has no extracted copy, and leaving the classifier
        // off produced `UnsatisfiedLinkError: Failed to locate library`.
        let sequence = TEST_SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "kaelis-classpath-natives-{}-{sequence}",
            std::process::id()
        ));
        let libraries = root.join("libraries");
        let jars = libraries.join("org/lwjgl/lwjgl/3.3.3");
        std::fs::create_dir_all(&jars).unwrap();
        for name in ["lwjgl-3.3.3.jar", "lwjgl-3.3.3-natives-windows.jar"] {
            std::fs::write(jars.join(name), b"jar").unwrap();
        }
        let version = serde_json::json!({
            "libraries": [
                {"name": "org.lwjgl:lwjgl:3.3.3", "downloads": {"artifact": {
                    "path": "org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3.jar"}}},
            ]
        });
        let mut collected = Vec::new();
        collect_version_jars(&version, &libraries, &mut collected);
        assert!(
            collected
                .iter()
                .any(|path| path.ends_with("lwjgl-3.3.3.jar")),
            "the API jar is missing: {collected:?}"
        );
        // A native classifier library, the shape modern manifests use.
        let classified = serde_json::json!({
            "libraries": [{
                "name": "org.lwjgl:lwjgl:3.3.3:natives-windows",
                "rules": [{"action": "allow", "os": {"name": "windows"}}],
                "downloads": {"artifact": {
                    "path": "org/lwjgl/lwjgl/3.3.3/lwjgl-3.3.3-natives-windows.jar"}}
            }]
        });
        let mut natives = Vec::new();
        collect_version_jars(&classified, &libraries, &mut natives);
        assert_eq!(
            natives,
            if cfg!(target_os = "windows") {
                vec![jars.join("lwjgl-3.3.3-natives-windows.jar")]
            } else {
                Vec::new()
            },
            "the native classifier jar must follow the platform rule"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_version_change_leaves_the_old_versions_jars_off_the_classpath() {
        // An instance that moved from 1.20.1 to 1.21.1 still has both sets of
        // jars under `libraries/`. Only the jars the current version document
        // names may reach the JVM; the stale copy used to shadow the new one.
        let sequence = TEST_SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "kaelis-classpath-switch-{}-{sequence}",
            std::process::id()
        ));
        let libraries = root.join("libraries");
        for (dir, file) in [
            (
                "com/mojang/datafixerupper/6.0.8",
                "datafixerupper-6.0.8.jar",
            ),
            (
                "com/mojang/datafixerupper/8.0.16",
                "datafixerupper-8.0.16.jar",
            ),
        ] {
            let path = libraries.join(dir).join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, b"jar").unwrap();
        }
        let version = serde_json::json!({
            "libraries": [{"name": "com.mojang:datafixerupper:8.0.16", "downloads": {
                "artifact": {"path": "com/mojang/datafixerupper/8.0.16/datafixerupper-8.0.16.jar"}}}]
        });
        let mut collected = Vec::new();
        collect_version_jars(&version, &libraries, &mut collected);
        assert_eq!(collected.len(), 1, "only the manifest jar: {collected:?}");
        assert!(
            collected[0].ends_with("datafixerupper-8.0.16.jar"),
            "the new version's jar must win: {collected:?}"
        );
        assert!(
            !collected
                .iter()
                .any(|path| path.to_string_lossy().contains("6.0.8")),
            "the previous version's jar must stay off the classpath"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Real-data version-change check. Prepare a temporary data directory that
    /// holds one real instance, then run:
    /// `KAELIS_REAL_TEST_DATA=<dir> KAELIS_REAL_INSTANCE_ID=<id> \
    ///  KAELIS_REAL_TARGET_VERSION=1.21.8 KAELIS_REAL_LAUNCH_SECONDS=15 \
    ///  cargo test -p kaelis-api --lib real_version_change -- --ignored --nocapture`
    ///
    /// The instance is moved to the target version the way the editor does
    /// (managed Java path cleared, record saved), repaired through the real
    /// Mojang pipeline, then its launch plan is checked file by file and the
    /// game is actually started for the requested number of seconds.
    #[tokio::test]
    #[ignore = "needs a prepared real instance in KAELIS_REAL_TEST_DATA"]
    async fn real_version_change_repairs_and_launches() {
        let Ok(data_dir) = std::env::var("KAELIS_REAL_TEST_DATA") else {
            return;
        };
        let target_version =
            std::env::var("KAELIS_REAL_TARGET_VERSION").unwrap_or_else(|_| "1.21.8".to_owned());
        let instance_id =
            std::env::var("KAELIS_REAL_INSTANCE_ID").unwrap_or_else(|_| "real-change".to_owned());
        let launch_seconds: u64 = std::env::var("KAELIS_REAL_LAUNCH_SECONDS")
            .ok()
            .and_then(|seconds| seconds.parse().ok())
            .unwrap_or(0);
        // SAFETY: this ignored test runs alone; no other thread reads the
        // environment while it points the launcher at the prepared data dir.
        unsafe {
            std::env::set_var("KAELIS_DATA_DIR", &data_dir);
        }
        let mut instance = Instance::load(&instance_id).expect("prepared instance record");
        let previous_version = instance.mc_version.clone();
        assert_ne!(previous_version, target_version);
        // Step 1: the editor saves the new version and clears a managed Java
        // path, exactly like `clear_stale_managed_java` in the window.
        instance.mc_version = target_version.clone();
        if instance
            .java_path
            .as_ref()
            .is_some_and(|path| path.starts_with(instance.root.join("runtime")))
        {
            instance.java_path = None;
        }
        instance.save().expect("save changed instance");
        // Step 2: health check sees the gap, repair fills it from Mojang.
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .unwrap();
        let before = crate::health::check(&instance);
        println!("before repair: {}", before.summary());
        assert!(!before.ready(), "the changed version needs repair");
        let report = crate::health::repair(&client, &mut instance, |_| {})
            .await
            .expect("repair from Mojang");
        println!("repair: {}", report.summary());
        let after = crate::health::check(&instance);
        assert!(after.ready(), "still not ready: {}", after.summary());
        let java = crate::runtime::resolve_java(&instance).expect("resolved java");
        println!("resolved java: {}", java.display());
        // 1.21.8 names java-runtime-delta (major 21); the old instance had a
        // Java 25 runtime path saved from 26.4.1 and must not reuse it.
        let java_text = java.to_string_lossy().replace('\\', "/");
        if target_version.starts_with("1.21") {
            assert!(
                !java_text.contains("java-runtime-epsilon")
                    && (java_text.contains("java-runtime-delta") || java_text.contains("/21.")),
                "wrong runtime after version change: {}",
                java.display()
            );
        }
        // Step 3: the files the new version manifest names all exist.
        let version_dir = instance.root.join("versions").join(&target_version);
        let version_json_path = version_dir.join(format!("{target_version}.json"));
        let version_json: Value =
            serde_json::from_slice(&std::fs::read(&version_json_path).unwrap()).unwrap();
        assert_eq!(
            version_json.get("id").and_then(Value::as_str),
            Some(target_version.as_str())
        );
        let client_jar = version_dir.join(format!("{target_version}.jar"));
        assert!(client_jar.is_file(), "client jar missing");
        let asset_index = version_json
            .pointer("/assetIndex/id")
            .and_then(Value::as_str)
            .expect("asset index id");
        assert!(
            instance
                .root
                .join("assets")
                .join("indexes")
                .join(format!("{asset_index}.json"))
                .is_file(),
            "asset index missing"
        );
        let libraries_root = instance.root.join("libraries");
        for library in version_json["libraries"].as_array().unwrap() {
            if !library_allowed(library) {
                continue;
            }
            let Some(path) = library
                .pointer("/downloads/artifact/path")
                .and_then(Value::as_str)
            else {
                continue;
            };
            let file = libraries_root.join(path);
            assert!(file.is_file(), "library missing: {}", file.display());
        }
        // Step 4: the launch plan uses the new version's files and arguments.
        let identity = LaunchIdentity::offline(
            "Probe".to_owned(),
            "00000000-0000-0000-0000-000000000000".to_owned(),
        );
        let plan = prepare_launch_plan(&instance, &identity).expect("launch plan");
        assert_eq!(plan.java, java, "plan must use the resolved runtime");
        let args: Vec<String> = plan
            .args
            .iter()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        let flag_value = |flag: &str| -> Option<String> {
            args.iter()
                .position(|arg| arg == flag)
                .and_then(|index| args.get(index + 1).cloned())
        };
        let main_class = version_json
            .get("mainClass")
            .and_then(Value::as_str)
            .expect("main class");
        assert!(
            args.iter().any(|arg| arg == main_class),
            "main class {main_class} missing from args"
        );
        let classpath = flag_value("-cp")
            .or_else(|| {
                args.iter()
                    .find_map(|arg| arg.strip_prefix("-Djava.class.path=").map(str::to_owned))
            })
            .expect("classpath argument");
        let classpath_entries: Vec<PathBuf> = std::env::split_paths(&classpath).collect();
        assert!(
            classpath_entries.iter().any(|path| path == &client_jar),
            "new client jar missing from classpath"
        );
        assert!(
            classpath_entries.iter().all(|path| path.is_file()),
            "classpath names a missing file"
        );
        // The old version's jars stay off the classpath: compare the shared
        // datafixer library path of the previous manifest with the new one.
        let old_json_path = instance
            .root
            .join("versions")
            .join(&previous_version)
            .join(format!("{previous_version}.json"));
        if let Ok(old_bytes) = std::fs::read(&old_json_path)
            && let Ok(old_json) = serde_json::from_slice::<Value>(&old_bytes)
        {
            let datafixer = |json: &Value| -> Option<PathBuf> {
                json["libraries"].as_array()?.iter().find_map(|library| {
                    let path = library
                        .pointer("/downloads/artifact/path")
                        .and_then(Value::as_str)?;
                    path.contains("datafixerupper")
                        .then(|| libraries_root.join(path))
                })
            };
            if let (Some(old_jar), Some(new_jar)) = (datafixer(&old_json), datafixer(&version_json))
            {
                if old_jar != new_jar {
                    assert!(
                        classpath_entries.contains(&new_jar)
                            && !classpath_entries.contains(&old_jar),
                        "stale datafixer jar from {previous_version} is still on the classpath"
                    );
                }
            }
        }
        assert_eq!(
            flag_value("--version").as_deref(),
            Some(target_version.as_str())
        );
        assert_eq!(flag_value("--assetIndex").as_deref(), Some(asset_index));
        assert_eq!(
            flag_value("--gameDir").as_deref(),
            Some(instance.root.to_string_lossy().as_ref())
        );
        assert_eq!(
            flag_value("--assetsDir").as_deref(),
            Some(instance.root.join("assets").to_string_lossy().as_ref())
        );
        println!(
            "launch plan OK: {main_class}, {} classpath entries",
            classpath_entries.len()
        );
        // Step 5: really start the game when asked to.
        if launch_seconds > 0 {
            let _ = kaelis_core::running::clear(&instance_id);
            let log = EphemeralLog::new(20_000);
            let (stop_sender, stop_receiver) = tokio::sync::watch::channel(false);
            let log_for_run = log.clone();
            let run = tokio::spawn(async move {
                run_instance(
                    instance,
                    identity,
                    log_for_run,
                    |pid| println!("game started, pid {pid}"),
                    Some(stop_receiver),
                )
                .await
            });
            tokio::time::sleep(std::time::Duration::from_secs(launch_seconds)).await;
            if run.is_finished() {
                let outcome = run.await.unwrap();
                let lines = log.snapshot();
                panic!(
                    "game exited before {launch_seconds}s: {outcome:?}\n{}",
                    lines.join("\n")
                );
            }
            let _ = stop_sender.send(true);
            let outcome = tokio::time::timeout(std::time::Duration::from_secs(20), run)
                .await
                .expect("game did not stop")
                .unwrap();
            println!("game stayed up {launch_seconds}s, then stopped: {outcome:?}");
            let lines = log.snapshot();
            let tail: Vec<&String> = lines.iter().rev().take(8).collect();
            for line in tail.into_iter().rev() {
                println!("game log: {line}");
            }
        }
        let _ = data_dir;
    }
}
