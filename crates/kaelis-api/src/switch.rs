//! Move an instance to another Minecraft version and carry its content along.
//!
//! Changing `mc_version` on its own leaves a `mods/` folder built for the old
//! version, which is the usual way a launcher produces a crash on first launch.
//! This module asks Modrinth's bulk hash endpoint for the newest build of every
//! installed file that matches the *target* version (and loader, for mods), then
//! replaces the file or disables it when no build exists.
//!
//! The plan is computed before anything is written, so the interface can show
//! what will change. Applying is transactional per file: a download is hash
//! verified, the replacement is written under its final name, and only then is
//! the old file removed. A failure leaves the old content in place.

use crate::downloader::{CancelFlag, DownloadError};
use crate::modrinth::{MODRINTH_API, ModVersion, ProjectInfo};
use crate::mods::ContentKind;
use kaelis_core::instance::Instance;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use thiserror::Error;

/// Files beyond this are left alone and counted, so a folder someone filled by
/// hand cannot turn one click into thousands of network requests.
const MAX_FILES: usize = 400;
/// Parallel downloads while applying. Three keeps a small instance quick without
/// saturating a home connection the game may share.
const APPLY_CONCURRENCY: usize = 3;
/// Unique names for the temporary files of one apply batch.
static APPLY_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Error)]
pub enum SwitchError {
    #[error("http: {0}")]
    Http(#[from] reqwest::Error),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("hash: {0}")]
    Hash(#[from] crate::hash::HashError),
    #[error("download failed: {0}")]
    Download(#[from] crate::downloader::DownloadError),
    #[error("could not hash installed files: {0}")]
    Join(String),
    #[error("Modrinth returned an unsafe file name: {0}")]
    UnsafeFile(String),
}

/// One installed file with a build that fits the target version.
#[derive(Debug, Clone, Serialize)]
pub struct ContentMove {
    pub kind: ContentKind,
    pub project_id: String,
    /// Project title when Modrinth answered the metadata call, else the id.
    pub title: String,
    /// File currently on disk, including a `.disabled` suffix.
    pub from_file: String,
    pub to_file: String,
    pub url: String,
    pub sha1: String,
    pub size: u64,
    /// Whether the old file was disabled; the replacement keeps that state.
    pub disabled: bool,
    pub channel: String,
}

/// A file no build could be found for. Applying disables it.
#[derive(Debug, Clone, Serialize)]
pub struct StaleFile {
    pub kind: ContentKind,
    pub file: String,
}

/// What a switch would do, computed without writing anything.
#[derive(Debug, Clone, Default, Serialize)]
pub struct SwitchReport {
    pub target_version: String,
    pub target_loader: String,
    pub moves: Vec<ContentMove>,
    /// Files already at the newest build for the target version.
    pub current: usize,
    /// Files Modrinth does not know, or knows no target build for.
    pub stale: Vec<StaleFile>,
    /// Files left out because the per-run cap was reached.
    pub skipped: usize,
}

impl SwitchReport {
    /// Whether applying would change anything at all.
    pub fn is_empty(&self) -> bool {
        self.moves.is_empty() && self.stale.is_empty()
    }

    pub fn summary(&self) -> String {
        if self.moves.is_empty() && self.stale.is_empty() {
            let mut text = format!(
                "Everything checked fits Minecraft {} ({} file{} checked",
                self.target_version,
                self.current,
                if self.current == 1 { "" } else { "s" }
            );
            if self.skipped > 0 {
                text.push_str(&format!(
                    ", {} left unchecked by the {}-file cap",
                    self.skipped, MAX_FILES
                ));
            }
            text.push_str(").");
            return text;
        }
        let mut parts = Vec::new();
        if !self.moves.is_empty() {
            parts.push(format!(
                "{} file{} replaced",
                self.moves.len(),
                if self.moves.len() == 1 { "" } else { "s" }
            ));
        }
        if self.current > 0 {
            parts.push(format!("{} already compatible", self.current));
        }
        if !self.stale.is_empty() {
            parts.push(format!("{} disabled as incompatible", self.stale.len()));
        }
        if self.skipped > 0 {
            parts.push(format!("{} left unchecked by the file cap", self.skipped));
        }
        format!(
            "Switched to Minecraft {}: {}.",
            self.target_version,
            parts.join(", ")
        )
    }
}

/// The extensions a channel can hold. Resource packs and shader packs are ZIPs;
/// mods are JARs.
fn extensions(kind: ContentKind) -> &'static [&'static str] {
    match kind {
        ContentKind::Mod => &["jar"],
        ContentKind::ResourcePack | ContentKind::Shader => &["zip"],
        ContentKind::Modpack => &[],
    }
}

/// Channels a switch reconciles. Modpacks own a whole instance, so they are not
/// part of an in-place switch.
const CHANNELS: [ContentKind; 3] = [
    ContentKind::Mod,
    ContentKind::ResourcePack,
    ContentKind::Shader,
];

/// One file in a channel, with the `.disabled` suffix already stripped.
#[derive(Debug, Clone)]
struct LocalFile {
    path: PathBuf,
    name: String,
    disabled: bool,
}

/// One channel's files, their hashes, and the provider's answer, gathered
/// before the bulk metadata call names every row.
struct ChannelScan {
    kind: ContentKind,
    files: Vec<LocalFile>,
    hashes: Vec<(String, bool)>,
    versions: HashMap<String, ModVersion>,
}

fn scan_channel(dir: &Path, kind: ContentKind) -> Vec<LocalFile> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let extensions = extensions(kind);
    let mut files = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if !path.is_file() {
                return None;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            let lower = name.to_ascii_lowercase();
            let (base, disabled) = match lower.strip_suffix(".disabled") {
                Some(base) => (base.to_owned(), true),
                None => (lower.clone(), false),
            };
            let enabled_name = if disabled {
                name[..name.len() - ".disabled".len()].to_owned()
            } else {
                name.clone()
            };
            if !extensions
                .iter()
                .any(|ext| base.ends_with(&format!(".{ext}")))
            {
                return None;
            }
            Some(LocalFile {
                path,
                name: enabled_name,
                disabled,
            })
        })
        .collect::<Vec<_>>();
    files.sort_by(|left, right| left.name.cmp(&right.name));
    files
}

/// Whether a provider-supplied name stays inside the channel folder.
fn safe_name(name: &str, kind: ContentKind) -> bool {
    let lower = name.to_ascii_lowercase();
    !name.is_empty()
        && name.len() <= 255
        && !name.contains('/')
        && !name.contains('\\')
        && Path::new(name)
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
        && extensions(kind)
            .iter()
            .any(|ext| lower.ends_with(&format!(".{ext}")))
}

/// Validate the provider name first, then add the `.disabled` suffix.
///
/// `safe_name` accepts only the channel extension, so checking the suffixed
/// name would reject every replacement of an already disabled file. The suffix
/// is a local marker, not part of the provider name.
fn staged_name(mv: &ContentMove) -> Result<String, SwitchError> {
    if !safe_name(&mv.to_file, mv.kind) {
        return Err(SwitchError::UnsafeFile(mv.to_file.clone()));
    }
    Ok(if mv.disabled {
        format!("{}.disabled", mv.to_file)
    } else {
        mv.to_file.clone()
    })
}

fn hash_files(files: &[LocalFile]) -> Result<Vec<(String, bool)>, SwitchError> {
    files
        .iter()
        .map(|file| {
            let hash = crate::updates::sha1_cached(&file.path)?;
            Ok((hash, file.disabled))
        })
        .collect()
}

/// Request body for Modrinth's bulk update endpoint.
///
/// `version_types` is the API's release-channel filter. The project decision is
/// stable-only: a version switch must not silently install a beta or alpha
/// build. Keeping the body in one helper makes that rule testable without a
/// server.
fn update_body(
    kind: ContentKind,
    hashes: &[String],
    target_version: &str,
    target_loader: &str,
) -> serde_json::Value {
    let mut body = serde_json::json!({
        "hashes": hashes,
        "algorithm": "sha1",
        "game_versions": [target_version],
        "version_types": ["release"],
    });
    // Loader facets only exist for mods; a shader pack works on any loader. A
    // vanilla target asks without a loader so a mod that does ship a compatible
    // build is still found.
    if kind.uses_loader() && !target_loader.eq_ignore_ascii_case("vanilla") {
        body["loaders"] = serde_json::json!([target_loader.to_ascii_lowercase()]);
    }
    body
}

/// The newest build of each hashed file that matches the target, keyed by hash.
async fn matching_versions(
    client: &reqwest::Client,
    kind: ContentKind,
    hashes: &[String],
    target_version: &str,
    target_loader: &str,
) -> Result<HashMap<String, ModVersion>, SwitchError> {
    let body = update_body(kind, hashes, target_version, target_loader);
    let url = format!("{MODRINTH_API}/version_files/update");
    let response = crate::retry::get_with_retry(&crate::retry::RetryPolicy::default(), || {
        client
            .post(&url)
            .header("User-Agent", kaelis_core::brand::user_agent())
            .header("Accept", "application/json")
            .json(&body)
    })
    .await?;
    Ok(response
        .error_for_status()?
        .json::<HashMap<String, ModVersion>>()
        .await?)
}

/// Project titles for the rows that need one. A metadata failure degrades to the
/// project id instead of discarding a usable plan.
async fn project_metadata(
    client: &reqwest::Client,
    ids: &[String],
) -> HashMap<String, ProjectInfo> {
    if ids.is_empty() {
        return HashMap::new();
    }
    let Ok(encoded) = serde_json::to_string(ids) else {
        return HashMap::new();
    };
    let url = format!("{MODRINTH_API}/projects");
    let response = crate::retry::get_with_retry(&crate::retry::RetryPolicy::default(), || {
        client
            .get(&url)
            .header("User-Agent", kaelis_core::brand::user_agent())
            .header("Accept", "application/json")
            .query(&[("ids", encoded.as_str())])
    })
    .await;
    let Ok(response) = response else {
        return HashMap::new();
    };
    let Ok(response) = response.error_for_status() else {
        return HashMap::new();
    };
    response
        .json::<Vec<ProjectInfo>>()
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|project| (project.id.clone(), project))
        .collect()
}

/// Compare one channel's files with the provider answer. Pure, so the rules can
/// be tested without a server.
fn plan_channel(
    kind: ContentKind,
    files: &[LocalFile],
    hashes: &[(String, bool)],
    versions: &HashMap<String, ModVersion>,
    projects: &HashMap<String, ProjectInfo>,
) -> (Vec<ContentMove>, usize, Vec<StaleFile>) {
    let mut moves = Vec::new();
    let mut current = 0;
    let mut stale = Vec::new();
    for (index, file) in files.iter().enumerate() {
        let Some((hash, disabled)) = hashes.get(index) else {
            continue;
        };
        let Some(version) = versions.get(hash) else {
            stale.push(StaleFile {
                kind,
                file: file.name.clone(),
            });
            continue;
        };
        if version
            .files
            .iter()
            .any(|candidate| candidate.hashes.sha1.eq_ignore_ascii_case(hash))
        {
            current += 1;
            continue;
        }
        let Some(best) = version
            .files
            .iter()
            .find(|candidate| candidate.primary)
            .or_else(|| version.files.first())
        else {
            stale.push(StaleFile {
                kind,
                file: file.name.clone(),
            });
            continue;
        };
        if !safe_name(&best.filename, kind) || best.url.is_empty() {
            stale.push(StaleFile {
                kind,
                file: file.name.clone(),
            });
            continue;
        }
        let title = projects
            .get(&version.project_id)
            .map(|project| project.title.clone())
            .unwrap_or_else(|| version.project_id.clone());
        moves.push(ContentMove {
            kind,
            project_id: version.project_id.clone(),
            title,
            // The real on-disk name: a disabled file keeps its suffix so
            // apply can remove it after the replacement is committed.
            from_file: file
                .path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| file.name.clone()),
            to_file: best.filename.clone(),
            url: best.url.clone(),
            sha1: best.hashes.sha1.clone(),
            size: best.size,
            disabled: *disabled,
            channel: if version.version_type.is_empty() {
                "release".to_owned()
            } else {
                version.version_type.clone()
            },
        });
    }
    (moves, current, stale)
}

/// Work out what a move to `target_version` would replace, for every channel the
/// instance owns.
pub async fn plan(
    client: &reqwest::Client,
    instance: &Instance,
    target_version: &str,
    target_loader: &str,
) -> Result<SwitchReport, SwitchError> {
    let mut report = SwitchReport {
        target_version: target_version.to_owned(),
        target_loader: target_loader.to_owned(),
        ..SwitchReport::default()
    };
    let mut project_ids = Vec::new();
    // Per-channel answers are collected first so one bulk metadata call names
    // every row. Hashes travel with their files: one pass reads each file once.
    let mut per_channel: Vec<ChannelScan> = Vec::new();
    for kind in CHANNELS {
        let dir = kind.install_dir(&instance.root);
        let mut files = scan_channel(&dir, kind);
        if files.is_empty() {
            continue;
        }
        if files.len() > MAX_FILES {
            report.skipped += files.len() - MAX_FILES;
            files.truncate(MAX_FILES);
        }
        // A vanilla instance cannot load a mod at all, so every jar is stale by
        // definition instead of being re-resolved to some other loader's build.
        if kind == ContentKind::Mod && target_loader.eq_ignore_ascii_case("vanilla") {
            report.stale.extend(files.into_iter().map(|file| StaleFile {
                kind,
                file: file.name,
            }));
            continue;
        }
        let hashes = hash_files(&files)?;
        let wire = hashes
            .iter()
            .map(|(hash, _)| hash.clone())
            .collect::<Vec<_>>();
        let versions =
            matching_versions(client, kind, &wire, target_version, target_loader).await?;
        project_ids.extend(versions.values().map(|version| version.project_id.clone()));
        per_channel.push(ChannelScan {
            kind,
            files,
            hashes,
            versions,
        });
    }
    project_ids.sort();
    project_ids.dedup();
    let projects = project_metadata(client, &project_ids).await;
    for scan in per_channel {
        let (moves, current, stale) = plan_channel(
            scan.kind,
            &scan.files,
            &scan.hashes,
            &scan.versions,
            &projects,
        );
        report.moves.extend(moves);
        report.current += current;
        report.stale.extend(stale);
    }
    Ok(report)
}

/// Download everything the plan needs and disable what has no target build.
///
/// Returns the number of files replaced. Old files are removed only after every
/// download in the batch passed its hash check, so a failed switch leaves the
/// instance exactly as it was.
pub async fn apply(
    client: &reqwest::Client,
    instance_root: &Path,
    report: &SwitchReport,
) -> Result<usize, SwitchError> {
    apply_cancellable(client, instance_root, report, &CancelFlag::new()).await
}

/// [`apply`] with a cooperative stop flag. A cancel before or during the
/// download batch removes every staged file and leaves the instance content
/// untouched, so no half-switched mod set can survive an erased instance.
pub async fn apply_cancellable(
    client: &reqwest::Client,
    instance_root: &Path,
    report: &SwitchReport,
    cancel: &CancelFlag,
) -> Result<usize, SwitchError> {
    let cancel_for_download = cancel.clone();
    apply_with_cancel(instance_root, report, cancel, |tasks| async move {
        crate::downloader::download_all_with_progress_cancellable(
            client,
            tasks,
            APPLY_CONCURRENCY,
            |_, _| {},
            &cancel_for_download,
        )
        .await
    })
    .await
}

/// One verified file waiting for its final name, with the file it replaces.
struct StagedFile {
    temp: PathBuf,
    target: PathBuf,
    previous: PathBuf,
}

/// The body of [`apply`] with the download step supplied by the caller, so a
/// test can force a failure without a network or a provider.
#[cfg(test)]
async fn apply_with<D, F>(
    instance_root: &Path,
    report: &SwitchReport,
    download: D,
) -> Result<usize, SwitchError>
where
    D: FnOnce(Vec<crate::downloader::DownloadTask>) -> F,
    F: std::future::Future<Output = Result<Vec<PathBuf>, crate::downloader::DownloadError>>,
{
    apply_with_cancel(instance_root, report, &CancelFlag::new(), download).await
}

async fn apply_with_cancel<D, F>(
    instance_root: &Path,
    report: &SwitchReport,
    cancel: &CancelFlag,
    download: D,
) -> Result<usize, SwitchError>
where
    D: FnOnce(Vec<crate::downloader::DownloadTask>) -> F,
    F: std::future::Future<Output = Result<Vec<PathBuf>, crate::downloader::DownloadError>>,
{
    if cancel.is_cancelled() {
        return Err(DownloadError::Cancelled.into());
    }
    let mut seen = HashSet::new();
    let mut tasks = Vec::new();
    let mut staged: Vec<StagedFile> = Vec::new();
    for mv in &report.moves {
        let name = staged_name(mv)?;
        let dir = mv.kind.install_dir(instance_root);
        let target = dir.join(&name);
        if !seen.insert(target.clone()) {
            continue;
        }
        std::fs::create_dir_all(&dir)?;
        let sequence = APPLY_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let temp = dir.join(format!(
            ".{name}.kaelis-{}-{sequence}.new",
            std::process::id()
        ));
        tasks.push(
            crate::downloader::DownloadTask::new(&mv.url, temp.clone(), &mv.sha1)
                .with_size(mv.size),
        );
        staged.push(StagedFile {
            temp,
            target,
            previous: dir.join(&mv.from_file),
        });
    }
    if !tasks.is_empty() {
        if let Err(error) = download(tasks).await {
            for file in &staged {
                let _ = std::fs::remove_file(&file.temp);
            }
            return Err(error.into());
        }
    }
    if cancel.is_cancelled() {
        for file in &staged {
            let _ = std::fs::remove_file(&file.temp);
        }
        return Err(DownloadError::Cancelled.into());
    }
    // Every file in the batch is verified before one final name changes, so a
    // failed download cannot leave half of a new mod set beside the old one.
    let mut committed: Vec<(PathBuf, Option<PathBuf>)> = Vec::new();
    for (sequence, file) in staged.iter().enumerate() {
        match commit_staged(&file.temp, &file.target, sequence) {
            Ok(backup) => committed.push((file.target.clone(), backup)),
            Err(error) => {
                // A rename can still fail after a download passed its hash (a
                // scanner or a lock). Put the old set back before returning, so
                // one file never has two builds in the folder.
                rollback_commits(&committed);
                // Files not committed yet still have a temporary copy; remove it
                // so a failed rename cannot leave staging files in mods.
                for pending in &staged[sequence..] {
                    let _ = std::fs::remove_file(&pending.temp);
                }
                return Err(error);
            }
        }
    }
    // The whole batch is at its final names; the old copies are no longer
    // needed. Keeping them until here is what lets a later failure roll back.
    for (_, backup) in &committed {
        if let Some(backup) = backup {
            let _ = std::fs::remove_file(backup);
        }
    }
    // A new file can carry the name of a different old file in the same batch.
    // Commit every file first, then remove only names that no committed file
    // now uses.
    let committed_targets = committed
        .iter()
        .map(|(target, _)| target.clone())
        .collect::<HashSet<_>>();
    let mut first_error = None;
    for file in &staged {
        if file.previous != file.target
            && !committed_targets.contains(&file.previous)
            && file.previous.is_file()
            && let Err(error) = std::fs::remove_file(&file.previous)
            && first_error.is_none()
        {
            first_error = Some(error);
        }
    }
    for stale in &report.stale {
        let dir = stale.kind.install_dir(instance_root);
        let path = dir.join(&stale.file);
        // A replacement in this batch may use the stale file's name; disabling
        // it would switch off the file that was just installed.
        if path.is_file() && !committed_targets.contains(&path) {
            // Disabling keeps the file for the user to reinstate by hand; a
            // version the file does not support is the one thing that must not
            // load.
            let disabled = dir.join(format!("{}.disabled", stale.file));
            if !disabled.exists() {
                std::fs::rename(&path, &disabled)?;
            }
        }
    }
    if let Some(error) = first_error {
        return Err(error.into());
    }
    Ok(staged.len())
}

/// Put a verified temporary file at its final name, keeping the old file as a
/// backup. Returns the backup path when a file was replaced; the caller removes
/// it after the whole batch commits, or restores it if a later rename fails. A
/// second file with the same target name is skipped, so the batch sequence is
/// enough to name the backup.
fn commit_staged(
    temp: &Path,
    target: &Path,
    sequence: usize,
) -> Result<Option<PathBuf>, SwitchError> {
    if !target.exists() {
        std::fs::rename(temp, target)?;
        return Ok(None);
    }
    let name = target
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "content".to_owned());
    let backup = target.with_file_name(format!(
        ".{name}.kaelis-old-{}-{sequence}",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&backup);
    std::fs::rename(target, &backup)?;
    match std::fs::rename(temp, target) {
        Ok(()) => Ok(Some(backup)),
        Err(error) => {
            let _ = std::fs::rename(&backup, target);
            Err(error.into())
        }
    }
}

/// Undo files already committed when a later rename fails. Best effort: a file
/// that cannot be removed or restored is left with its backup, never deleted.
fn rollback_commits(committed: &[(PathBuf, Option<PathBuf>)]) {
    for (target, backup) in committed.iter().rev() {
        let _ = std::fs::remove_file(target);
        if let Some(backup) = backup {
            let _ = std::fs::rename(backup, target);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ContentMove, LocalFile, SwitchReport, commit_staged, plan_channel, safe_name, staged_name,
        update_body,
    };
    use crate::modrinth::{FileHashes, ModVersion, ModVersionFile, ProjectInfo};
    use crate::mods::ContentKind;
    use std::collections::HashMap;
    use std::path::PathBuf;

    fn version(project: &str, number: &str, file: &str, sha1: &str) -> ModVersion {
        ModVersion {
            id: "version".to_owned(),
            project_id: project.to_owned(),
            version_number: number.to_owned(),
            game_versions: vec!["1.21.1".to_owned()],
            loaders: vec!["fabric".to_owned()],
            version_type: "release".to_owned(),
            files: vec![ModVersionFile {
                url: format!("https://cdn.example/{file}"),
                filename: file.to_owned(),
                primary: true,
                size: 1024,
                hashes: FileHashes {
                    sha1: sha1.to_owned(),
                    sha512: String::new(),
                },
            }],
            dependencies: Vec::new(),
        }
    }

    fn local(name: &str, disabled: bool) -> LocalFile {
        let on_disk = if disabled {
            format!("{name}.disabled")
        } else {
            name.to_owned()
        };
        LocalFile {
            path: PathBuf::from(format!("/mods/{on_disk}")),
            name: name.to_owned(),
            disabled,
        }
    }

    fn project(id: &str, title: &str) -> ProjectInfo {
        ProjectInfo {
            id: id.to_owned(),
            slug: None,
            title: title.to_owned(),
            description: String::new(),
            downloads: 0,
            icon_url: None,
            project_type: Some("mod".to_owned()),
        }
    }

    #[test]
    fn a_file_with_a_target_build_is_moved() {
        let files = vec![local("sodium-1.21.jar", false)];
        let hashes = vec![("old".to_owned(), false)];
        let versions = HashMap::from([(
            "old".to_owned(),
            version("AANobbMI", "0.6.0", "sodium-0.6.0.jar", "new"),
        )]);
        let projects = HashMap::from([("AANobbMI".to_owned(), project("AANobbMI", "Sodium"))]);
        let (moves, current, stale) =
            plan_channel(ContentKind::Mod, &files, &hashes, &versions, &projects);
        assert_eq!(current, 0);
        assert!(stale.is_empty());
        assert_eq!(moves.len(), 1);
        assert_eq!(moves[0].from_file, "sodium-1.21.jar");
        assert_eq!(moves[0].to_file, "sodium-0.6.0.jar");
        assert_eq!(moves[0].title, "Sodium");
    }

    #[test]
    fn the_current_file_is_counted_not_downloaded_again() {
        let files = vec![local("sodium.jar", false)];
        let hashes = vec![("same".to_owned(), false)];
        let versions = HashMap::from([(
            "same".to_owned(),
            version("AANobbMI", "0.6.0", "sodium.jar", "same"),
        )]);
        let (moves, current, stale) = plan_channel(
            ContentKind::Mod,
            &files,
            &hashes,
            &versions,
            &HashMap::new(),
        );
        assert!(moves.is_empty());
        assert_eq!(current, 1);
        assert!(stale.is_empty());
    }

    #[test]
    fn a_disabled_file_stays_disabled_after_the_swap() {
        let files = vec![local("old.jar", true)];
        let hashes = vec![("old".to_owned(), true)];
        let versions = HashMap::from([("old".to_owned(), version("p", "2", "new.jar", "new"))]);
        let (moves, _, _) = plan_channel(
            ContentKind::Mod,
            &files,
            &hashes,
            &versions,
            &HashMap::new(),
        );
        assert!(moves[0].disabled);
        assert_eq!(moves[0].from_file, "old.jar.disabled");
    }

    #[test]
    fn unknown_files_are_reported_stale_not_silently_kept() {
        let files = vec![local("private.jar", false)];
        let hashes = vec![("zzz".to_owned(), false)];
        let (moves, current, stale) = plan_channel(
            ContentKind::Mod,
            &files,
            &hashes,
            &HashMap::new(),
            &HashMap::new(),
        );
        assert!(moves.is_empty());
        assert_eq!(current, 0);
        assert_eq!(stale.len(), 1);
        assert_eq!(stale[0].file, "private.jar");
    }

    #[test]
    fn the_summary_names_the_target_and_the_work() {
        let report = SwitchReport {
            target_version: "1.20.1".to_owned(),
            moves: vec![ContentMove {
                kind: ContentKind::Mod,
                project_id: "x".to_owned(),
                title: "X".to_owned(),
                from_file: "x.jar".to_owned(),
                to_file: "x-2.jar".to_owned(),
                url: String::new(),
                sha1: String::new(),
                size: 1,
                disabled: false,
                channel: "release".to_owned(),
            }],
            current: 2,
            ..SwitchReport::default()
        };
        let summary = report.summary();
        assert!(summary.contains("1.20.1"));
        assert!(summary.contains("1 file replaced"));
        assert!(summary.contains("2 already compatible"));
    }

    #[test]
    fn a_disabled_replacement_is_staged_with_the_suffix() {
        let mv = ContentMove {
            kind: ContentKind::Mod,
            project_id: "x".to_owned(),
            title: "X".to_owned(),
            from_file: "old.jar.disabled".to_owned(),
            to_file: "new.jar".to_owned(),
            url: String::new(),
            sha1: String::new(),
            size: 1,
            disabled: true,
            channel: "release".to_owned(),
        };
        assert_eq!(staged_name(&mv).unwrap(), "new.jar.disabled");
    }

    #[test]
    fn a_verified_commit_returns_the_old_file_as_a_backup() {
        let unique = super::APPLY_SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "kaelis-switch-commit-{}-{unique}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let temp = dir.join("new.part");
        let target = dir.join("sodium.jar");
        std::fs::write(&temp, b"new").unwrap();
        std::fs::write(&target, b"old").unwrap();

        let backup = commit_staged(&temp, &target, 0).unwrap().unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"new");
        assert_eq!(std::fs::read(&backup).unwrap(), b"old");
        assert!(!temp.exists());
        std::fs::remove_file(&backup).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn content_move(from: &str, to: &str) -> ContentMove {
        ContentMove {
            kind: ContentKind::Mod,
            project_id: "p".to_owned(),
            title: "P".to_owned(),
            from_file: from.to_owned(),
            to_file: to.to_owned(),
            url: "https://cdn.example/file.jar".to_owned(),
            sha1: String::new(),
            size: 0,
            disabled: false,
            channel: "release".to_owned(),
        }
    }

    fn test_root(tag: &str) -> PathBuf {
        let unique = super::APPLY_SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "kaelis-switch-{tag}-{}-{unique}",
            std::process::id()
        ));
        std::fs::create_dir_all(root.join("mods")).unwrap();
        root
    }

    fn names(dir: &std::path::Path) -> Vec<String> {
        let mut names = std::fs::read_dir(dir)
            .unwrap()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        names.sort();
        names
    }

    #[tokio::test]
    async fn a_failed_download_keeps_every_old_file_and_removes_staging() {
        let root = test_root("failed");
        let mods = root.join("mods");
        std::fs::write(mods.join("old-a.jar"), b"old a").unwrap();
        std::fs::write(mods.join("old-b.jar"), b"old b").unwrap();
        let report = SwitchReport {
            target_version: "1.21.1".to_owned(),
            moves: vec![
                content_move("old-a.jar", "new-a.jar"),
                content_move("old-b.jar", "new-b.jar"),
            ],
            ..SwitchReport::default()
        };

        let error = super::apply_with(&root, &report, |tasks| async move {
            assert_eq!(tasks.len(), 2);
            // One file arrives; the other fails. Nothing may be committed.
            std::fs::write(&tasks[0].dest, b"new a").unwrap();
            Err(crate::downloader::DownloadError::InsecureUrl(
                "forced failure".to_owned(),
            ))
        })
        .await
        .unwrap_err();

        assert!(matches!(error, super::SwitchError::Download(_)), "{error}");
        assert_eq!(std::fs::read(mods.join("old-a.jar")).unwrap(), b"old a");
        assert_eq!(std::fs::read(mods.join("old-b.jar")).unwrap(), b"old b");
        assert_eq!(names(&mods), ["old-a.jar", "old-b.jar"]);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[tokio::test]
    async fn a_new_name_reusing_an_old_name_does_not_delete_the_new_file() {
        let root = test_root("collision");
        let mods = root.join("mods");
        std::fs::write(mods.join("a.jar"), b"old a").unwrap();
        std::fs::write(mods.join("b.jar"), b"old b").unwrap();
        let report = SwitchReport {
            target_version: "1.21.1".to_owned(),
            moves: vec![
                content_move("a.jar", "b.jar"),
                content_move("b.jar", "c.jar"),
            ],
            ..SwitchReport::default()
        };

        let replaced = super::apply_with(&root, &report, |tasks| async move {
            std::fs::write(&tasks[0].dest, b"new a").unwrap();
            std::fs::write(&tasks[1].dest, b"new c").unwrap();
            Ok(tasks.iter().map(|task| task.dest.clone()).collect())
        })
        .await
        .unwrap();

        assert_eq!(replaced, 2);
        assert!(!mods.join("a.jar").exists());
        // b.jar is old B's name but new A's file: it must survive the cleanup.
        assert_eq!(std::fs::read(mods.join("b.jar")).unwrap(), b"new a");
        assert_eq!(std::fs::read(mods.join("c.jar")).unwrap(), b"new c");
        assert_eq!(names(&mods), ["b.jar", "c.jar"]);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[tokio::test]
    async fn a_failed_commit_restores_the_files_already_replaced() {
        let root = test_root("rollback");
        let mods = root.join("mods");
        std::fs::write(mods.join("old-a.jar"), b"old a").unwrap();
        std::fs::write(mods.join("keep-b.jar"), b"old b").unwrap();
        let report = SwitchReport {
            target_version: "1.21.1".to_owned(),
            moves: vec![
                content_move("old-a.jar", "new-a.jar"),
                // A provider can publish a new build under the same file name.
                content_move("keep-b.jar", "keep-b.jar"),
            ],
            ..SwitchReport::default()
        };
        // Occupy the second commit's backup name with a directory. Its rename
        // fails after the first file was already committed, which forces the
        // rollback path.
        let blocker = mods.join(format!(".keep-b.jar.kaelis-old-{}-1", std::process::id()));
        std::fs::create_dir(&blocker).unwrap();

        let error = super::apply_with(&root, &report, |tasks| async move {
            std::fs::write(&tasks[0].dest, b"new a").unwrap();
            std::fs::write(&tasks[1].dest, b"new b").unwrap();
            Ok(tasks.iter().map(|task| task.dest.clone()).collect())
        })
        .await
        .unwrap_err();

        assert!(matches!(error, super::SwitchError::Io(_)), "{error}");
        assert!(!mods.join("new-a.jar").exists());
        assert_eq!(std::fs::read(mods.join("old-a.jar")).unwrap(), b"old a");
        assert_eq!(std::fs::read(mods.join("keep-b.jar")).unwrap(), b"old b");
        std::fs::remove_dir_all(&blocker).unwrap();
        assert_eq!(names(&mods), ["keep-b.jar", "old-a.jar"]);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_update_body_asks_for_stable_releases_only() {
        let body = update_body(ContentKind::Mod, &["abc".to_owned()], "1.21.1", "fabric");
        assert_eq!(body["version_types"], serde_json::json!(["release"]));
        assert_eq!(body["loaders"], serde_json::json!(["fabric"]));
        assert_eq!(body["game_versions"], serde_json::json!(["1.21.1"]));
    }

    #[test]
    fn the_summary_names_files_left_unchecked() {
        let report = SwitchReport {
            target_version: "1.21.1".to_owned(),
            current: 400,
            skipped: 25,
            ..SwitchReport::default()
        };
        let summary = report.summary();
        assert!(summary.contains("25 left unchecked"), "{summary}");
        assert!(summary.contains("file cap"), "{summary}");
    }

    #[test]
    fn only_the_channel_extension_is_accepted() {
        assert!(safe_name("sodium.jar", ContentKind::Mod));
        assert!(!safe_name("sodium.zip", ContentKind::Mod));
        assert!(safe_name("faithful.zip", ContentKind::ResourcePack));
        assert!(!safe_name("faithful.jar", ContentKind::Shader));
        assert!(!safe_name("../escape.zip", ContentKind::Shader));
    }
}
