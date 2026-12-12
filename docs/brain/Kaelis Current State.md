---
type: reference
summary: Current Kaelis release, repo, site, dependency and open-item snapshot.
project: Kaelis
created: 2026-11-10
last_touched: 2026-12-12
title: Kaelis Current State
tags:
  - kaelis
  - state
status: active
updated: 2026-12-12
---

# Kaelis Current State

> [!info] Snapshot
> Latest published release **v0.4.17** (2026-12-12). It makes a failed switch
> commit roll back to the old set, keeps a new file whose name matches another
> old file, and rejects unused version filters.

## Repo

- Release commit `a02b1dd` (0.4.17), after `1214082` (0.4.16 snapshot and
  switch batch) and `098af37` (0.4.15 release assets and brain). The site,
  checksum and brain record is `928e1e7`.
- CI run `48938582808` passed the Windows, macOS and Linux test jobs and the
  "Site assets" check. The first run (`48935826588`) had the platform jobs green
  and the site check red because the page still said 0.4.16 during the release
  build. Release run `48935826662` succeeded.
- Tag `v0.4.17` is `a02b1dd` (2026-12-12). Published assets: EXE 17,188,864 B
  `e96f8b60…`, setup 6,034,482 B `516a9985…`, DMG 17,610,900 B `256ea0de…`,
  macOS ZIP 15,496,684 B `435ffc3d…`, deb 8,444,660 B `a45d57df…`, AppImage
  11,147,768 B `2fe171be…`, tar.gz 11,145,628 B `f1e980b6…`. All seven passed
  `sha256sum -c`; the EXE reports `Kaelis 0.4.17`.
- 0.4.16 assets: EXE 17,184,256 B `b8649cf5…`, setup 6,032,809 B `f6db51ab…`,
  DMG 17,606,085 B `c33d812e…`, macOS ZIP 15,491,126 B `282b3a96…`, deb
  8,445,020 B `9e89e97a…`, AppImage 11,155,960 B `0a4f2e40…`, tar.gz 11,144,924 B
  `50d46d03…`. All passed `sha256sum -c`.
- Local gates on 2026-12-12: `cargo fmt --all -- --check`, 13 switch tests, 14
  launcher tests, and clippy for `kaelis-api` and `kaelis-launcher` with
  `-D warnings`. CI runs the full workspace on Windows, macOS and Linux.
- The local Windows binary is 16,638,464 B (0.4.15, Rust 1.100). The published
  Rust 1.89 EXE is 17,188,864 B, 4,608 B larger than 0.4.16 and 46,592 B above
  0.4.14. No size reduction is claimed.
- `cargo test --workspace` covers 13 switch tests: the disabled-file staging,
  the `version_types: ["release"]` body, a forced failed download, the old-name
  collision and a failed commit rollback.

## 0.4.17

- `apply` keeps every old file as a backup until the whole batch commits. If a
  later rename fails, committed files are removed and their backups restored.
- Cleanup builds the committed target set before it removes old names. A new
  file named like a different old file (`a.jar` → `b.jar` while old `b.jar` →
  `c.jar`) stays, and a stale entry with a committed name is not disabled.
- A forced failed download test asserts both old files stay and no temporary
  file remains. A second test covers the old-name collision; a third blocks a
  backup name to force a failed commit and asserts the first replacement is
  rolled back.
- Any version filter (`--show-snapshots`, `--hide-snapshots`, `--show-alpha`,
  `--show-beta`) requires `--list-versions`. `--status --show-snapshots` and
  `--status --hide-snapshots` exit 2.

## 0.4.16

- `--list-versions` now defaults to stable releases. `--show-snapshots` opts in
  and `--hide-snapshots` stays accepted. A live run of the local 0.4.16 release
  binary returned 30 releases, 0 snapshots; with `--show-snapshots` it returned
  2 releases and 28 snapshots.
- The switch downloads every replacement to a `.kaelis-<pid>-<seq>.new` name and
  verifies its hash. Final names change only after the whole batch passes; a
  failed batch deletes its temporary files. `commit_staged` keeps the old file
  as a backup until the rename succeeds.
- `ContentMove.from_file` now carries the real on-disk name, so a disabled
  `old.jar.disabled` is removed after `new.jar.disabled` is committed.
- The page and README no longer say "fastest, lightest". No competitor run
  exists, so the page makes no top-1 claim.
- The bulk switch still uses Modrinth's hash index. A CurseForge-only file with
  no Modrinth match is disabled rather than loaded against the new version.

## 0.4.15

- Content asks Modrinth and CurseForge in separate tasks. The first answer
  replaces the list and paints; the second merges through
  `ModSearchResults::absorb`. A six-second bound reports an unavailable
  provider without blocking the other.
- A completed `InstalledScan` and `ContentLibrary` are cached per instance for
  the session, up to 12 entries. A return visit paints the counts and installed
  list while a fresh scan runs.
- `mod_search_received` and `mod_stream_reset` reset at every new search. Without
  that reset a second query was ignored.
- Icons send a coalesced repaint (`send_event_soon`, 80 ms) so a page of 60
  icons does not wake 60 frames.
- Snapshot, alpha and beta filters default off (`LauncherSettings`). Existing
  saved choices stay.
- The instance editor's Minecraft field is a combo box over `self.versions`.
  Saving a version or loader re-resolves content; Play repairs missing game
  files, Java and loader.
- The opaque shell no longer asks DWM for `DWMWA_SYSTEMBACKDROP_TYPE`. The 0.4.14
  acrylic request could not show through the opaque surface; only the immersive
  dark mode remains.
- `switch.rs` sends `version_types: ["release"]` to Modrinth, validates the
  provider name before appending `.disabled`, includes the 400-file cap in the
  summary, and reports skipped files as a warning.
- `reconcile_content` is single-flight through `switching_instance`; Play, Edit
  and a second switch wait until `ContentSwitched` clears it.
- `loading lag on Content` has no end-to-end before/after timing. The visual
  captures show the first page and the version combo; the network latency
  measurement is Modrinth ~0.25–0.36 s and `api.curse.tools` ~0.16–0.71 s.

## Bench

- `tools/bench.ps1`, five runs, 2026-12-11, final local build: 60 ms CLI (p95
  65 ms), 159 ms warm empty window, 158 ms with 200 jars, 90.5/91.1 MB private,
  0.00 % idle. The first empty run was 419 ms cold, then 155–168 ms.
- 0.4.14 control: 62 ms CLI, 422 ms empty, 539 ms heavy, 91.1/91.8 MB private,
  0.00 % idle. The 0.4.15 cold run matches that empty control; no speedup is
  claimed.
- Historical `bench-lite` memory is still the real measured win: 86.6 MB on
  0.3.7 to 18.9 MB on 0.4.6. The site now labels the 297 ms / 18.9 MB hero
  figures as the 0.4.6 bench-lite run.
- The 0.4.13 interleaved startup audit remains a separate dataset: 568.6 /
  508.3 / 498.7 ms median for 0.4.10 / 0.4.11 / 0.4.12.

## Site

- Committed page: `softwareVersion` 0.4.17, footer v0.4.17, sitemap lastmod
  2026-12-12. The size and hash slots carry the v0.4.17 assets, and
  `site/downloads/SHA256SUMS.txt` is the published file.
- Pages hydrates from `releases/latest`; the release event dispatched a deploy.
  Confirm the live page after the deploy finishes.
- Smart picker and direct rows still cover Windows EXE/setup, macOS DMG/ZIP and
  Linux `.deb`/AppImage/`tar.gz`. No Windows ZIP.
- One inline document, no third-party request, no analytics. Seven 1080×700
  views remain from 0.4.6; the Content and editor surfaces were re-captured from
  0.4.15 on 2026-12-11 and look correct.
- The page says “a fast, light native launcher”. No competitor run exists, so
  there is **no top-1 claim**; the page keeps measured local numbers only.

## Environment

- Local MSVC Rust is installed. `cargo`, `rustc` and the Visual Studio C++ build
  tools run on this host. CI still pins Rust 1.89.0 for release builds.
- Obsidian vault: `C:\Users\Admin\Documents\Obsidian Vault`, brain at
  `01-Projects/Kaelis/Brain`. Sync with the explicit `-VaultPath` argument.
- The GitHub app is connected as `github_ortol-downby` (fuvji). Git has a
  cached GitHub credential after the browser verification; keep it out of notes
  and commits.

## Dependencies

- CI and release pin Rust **1.89.0**. `uuid` 1.29.2 requires 1.89, while
  `objc2` 0.4.1 (through `winit` 0.29) still builds on 1.89 and 1.90 but fails
  on the current stable. The workspace minimum remains 1.85.
- `reqwest` uses one TLS stack: `default-features=false` with
  `json,rustls-tls,stream,http2,charset,macos-system-configuration`.
  `native-tls`, OpenSSL and `schannel` stay out of the graph; `socket2` is pinned
  at 0.4.10 because 0.4.11 is yanked.
- `libc` is a Unix-only dependency in `kaelis-core`. The Unix advisory-lock
  and process checks need it; Windows no longer links it. Crates inherit
  `rust-version` and `license-file`; redundant `homepage` fields are gone.
- Six Dependabot PRs remain open and unmerged (#1–#6): the actions group,
  `tray-icon` 0.26, `sha1` 0.11, `rfd` 0.16, `base64` 0.23.1 and `zip` 9.8.2.
  0.4.17 ships without them.

## Loaders

- Fabric and Quilt install from their meta profiles (`loader.rs`).
- Forge and NeoForge install through their own official installers
  (`forge.rs`): build resolved from the promotion table or Maven metadata,
  installer SHA-1 verified, then `java -jar … --installClient`.
- Since 0.4.13 setup is one ordered chain: restore game files and metadata,
  install the JVM the metadata names, then install the loader. The
  `installing_*` states keep Play disabled.
- A fast regression asserts the stage order. The ignored real-network test
  installs Java, vanilla and Forge on a clean root; it was not run this pass.

## Open

- Run one real version switch on a test instance (not user data): 40 mods and a
  shader pack from 1.20.1 Fabric to 1.21.4 NeoForge; record replaced, current and
  disabled counts and a first launch. The unit tests cover the planning and
  staging rules, not a live Modrinth answer.
- Confirm a second Content search replaces the first page in the running app.
  The reset is in code; no automated UI test drives two queries.
- The switch commit rollback is unit-tested by blocking a backup name. A live
  switch with a locked file was not run.
- Windows 10's `SetWindowRgn` rounded region is compiled and CI-green but has not
  been confirmed on a Windows 10 desktop.
- No competitor benchmark was run. Do not call Kaelis top-1 on any axis.
- Review and merge the six green Dependabot PRs with the next version bump;
  moving past Rust 1.89 requires upgrading `winit`/`eframe` away from `objc2`
  0.4.1.
- A tray-restore click on the published EXE is still a manual check.

## Links

- [[Kaelis Brain]]
- [[Kaelis Build And Release]]
- [[Kaelis Roadmap]]
