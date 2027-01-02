---
type: reference
summary: Current Kaelis release, repo, site, dependency and open-item snapshot.
project: Kaelis
created: 2026-11-10
last_touched: 2027-01-02
title: Kaelis Current State
tags:
  - kaelis
  - state
status: active
updated: 2027-01-02
---

# Kaelis Current State

> [!info] Snapshot
> Current release **v0.4.22** (2027-01-02). Text-editing release on the 0.4.21
> size profile: Select all / Copy / Cut / Paste buttons under every text field
> and Ctrl/Cmd + A/C/X/V in every field, clipboard file paste, preload and tray
> host threads, off-thread DWM frame, staged quiet updates and a scanline icon.
> Published EXE 11,389,952 B, up 20,480 B (+0.18 %) from 0.4.21's 11,369,472 B;
> the other artifacts moved +0.05–0.19 %. No bar, rail or layout change; the
> 0.4.19 14-facet aurora crystal, Above normal priority and compact 960×600
> window stand.

## Repo

- Working branch `main`; latest tag `v0.4.22` (see release record below).

## 0.4.23

- **Erase cancels a live download.** Erase on a downloading instance cancels
  the worker's `CancelFlag`, waits for the worker handle off the UI thread,
  then deletes the tree with a short retry for lingering Windows handles and
  removes the record. Vanilla, runtime, Fabric/Quilt/Forge loaders, Forge's
  installer (`kill_on_drop`), launch repair, content installs and the
  version-change content switch all take the cancel path; download batches
  use `try_collect` so no remaining future keeps running. Staging `.part`
  files vanish with their future via the `StagingFile` guard. `KaelisApp`
  tracks `download_jobs` (instance, flag, handle) and per-kind attempt
  counters (`vanilla_attempt`, `runtime_attempt`, `loader_attempt`,
  `repair_attempt`, `switch_attempt`) so a late event from a cancelled
  attempt is dropped, even when a new instance reuses the id. `erase_instance`
  dropped the old "Wait for the current install" refusal and calls
  `cancel_mod_install` for a matching queued install.
- **Version changes launch normally.** `launch::prepare_launch_plan` replaces
  the whole-tree `collect_jars` walk with manifest-ordered
  `collect_version_jars` plus loader `library_paths` and the client jar
  (skipped only for the Forge bootstraplauncher), keeping first-wins dedupe.
  `runtime::resolve_java` ignores a configured path inside `<root>/runtime`
  whose major disagrees with the new version's `javaVersion` and drops the
  last-resort managed fallback when a major is required.
  `clear_stale_managed_java` clears a managed `java_path` when the editor
  changes a version; `InstanceRepaired` reloads the saved record. `health::
  repair_cancellable` re-checks readiness after the GameFiles stage, so a
  version document downloaded for the first time adds the Java (and loader)
  stages the new metadata names instead of continuing into a missing runtime.
- **Content manager selection.** Installed lists (mods, resource packs, shader
  packs) gained a real selection model: `content_selection`, anchor, owner
  (instance + channel) and a cut/copy `content_clipboard`. Rows paint an accent
  wash (`accent_wash`, alpha 36) with a 2.5 px accent rail; plain click selects
  one, Ctrl/Cmd+click toggles, Shift+click selects the visible range, Select
  all marks the visible list, Esc/Clear empties it. A compact strip shows
  "N selected" with Enable, Disable, Copy, Cut, Erase and Paste; Paste never
  overwrites (`unique_destination` gives "stem (2).ext"), Cut moves with a
  rename or copy+delete fallback, Copy duplicates. Selection is pruned against
  each fresh scan (`prune_content_selection` on `InstalledScan`), follows
  renamed files on enable/disable, drops deleted paths from selection and
  clipboard, and becomes the pasted rows after paste. The old header "Copy"
  (names list) is now "Copy list".
- **Deep-scan fixes.** `download_all_with_progress_cancellable` uses
  `try_collect` (first error/cancel stops the rest); the installed scan cache
  holds at most 8 entries and evicts a non-selected one instead of clearing
  all at 12; `Instance::erase_in` retries `remove_dir_all` up to 24 times
  (20–160 ms backoff, failure path only).
- **Tests added.** downloader: live local slow-HTTP transfer cancelled mid-body
  (Cancelled error, no staging or finished file) plus the pre-network cancel
  batch test; runtime: managed runtime for another Java major is not reused
  after a version change; vanilla (ignored): real Mojang install cancelled
  mid-batch, no `.part`/`.tmp` files and no version metadata left; launch
  (ignored): real instance copied from the machine's `d` instance, moved from
  26.4.1 to 1.21.8 (managed Java 25 path cleared), repaired from Mojang (Java
  21 runtime `java-runtime-delta` + 1.21.8 files), plan checked (main class,
  69 classpath entries with old datafixer jar absent, args `--version 1.21.8`,
  asset index, game dir, assets dir) and really launched for 15 s (texture
  atlases created, then stopped); gui: selection click/Ctrl/Shift/Select all/
  prune, paste naming/move, managed Java clearing on version change.
- **Local verification (2027-01-02).** MinGW-w64 gcc 16.2.0 + rustc 1.101.0
  GNU (`stable-x86_64-pc-windows-gnu`): `cargo fmt --all --check` pass;
  `cargo test -p kaelis-api --lib` 186 passed / 0 failed / 7 ignored;
  `cargo test -p kaelis-gui --lib` 68 passed / 0 failed / 1 ignored;
  ignored real tests passed: `a_cancelled_install_stops_mid_download…`
  (0.31 s) and `real_version_change_repairs_and_launches` (23.7 s, 15 s
  in-game). Clippy is not installed locally; CI is the lint gate.
- **GUI check with `computer` tools (local GNU exe, temp data dir).**
  Installed content list: click selects one row (accent wash + rail), Select all
  marks all 6 rows and the strip shows "6 selected", Copy then Paste creates
  `alpha-mod (2).jar`-style copies (never overwrites), selects the 6 new rows
  and refreshes the list to 12, Clear removes the selection, action Erase deletes
  the one selected file ("Erased 1 item(s), 1.8 MiB removed"). Erase during a
  live 26.4.1 vanilla install: status "Stopping the download and erasing
  dlprobe…" then "Erased dlprobe. 162 files, 84.1 MiB removed." (full install is
  5884 files, 683.7 MiB); `instances/dlprobe/` and `dlprobe.json` were gone and
  no `.part`/`.tmp` files remained. Ctrl/Shift synthetic clicks did not carry
  modifiers through the driver; those paths stay covered by unit tests.

### Release record

- Pending release work.

## 0.4.22

- **Text editing buttons and shortcuts.** Every text field and text area has a
  compact row of thin, rounded buttons under it (Select all, Copy, Cut, Paste,
  9.5 pt, never bold). Field ids are stable (`TEXT_FIELD_IDS`); a click queues
  an `EditAction` in egui temp memory, and `apply_pending_edit` requests focus
  and posts the same event egui-winit sends for the key (`Key::A` + `COMMAND`,
  `Event::Copy`, `Event::Cut`, `Event::Paste` with `clipboard_paste_text`), so
  cursor, selection and undo stay egui's own. `keep_cut_to_selection` stops
  Ctrl/Cmd+X and the Cut button from wiping a field with no selection. Search
  pills lost their inline Paste (it lives in the toolbar under the pill); the
  artwork picture button is now "Paste image".
- **Clipboard files.** `clipboard_paste_text(target)` pastes clipboard text
  first; a copied file list (CF_HDROP, no text event) pastes the full path in
  `PATH_FIELD_IDS` (Import file, Java, artwork) and the file name elsewhere.
  `handle_paste_fallback` injects `Event::Paste` for the focused text field
  and only routes a copied picture to artwork when no text field has focus, or
  in the artwork field itself.
- **Startup work (deep scan).** `start_preload` reads instances, cards,
  accounts and automation on a `kaelis-preload` thread while eframe creates
  the context; `KaelisApp::new` joins it and settles the zoom factor before
  the first frame. `tray::TrayHost` builds the tray on a `kaelis-tray-host`
  thread with its own `GetMessageW` loop on Windows and posts `WM_QUIT` on
  drop; failure sends `GuiEvent::TrayUnavailable`. `setup_window_frame` runs
  the DWM frame calls on a worker with 40 × 5 ms retries and a `painted_once`
  fallback; `disable_fullscreen_optimizations` writes the
  `DISABLEDXMAXIMIZEDWINDOWEDMODE` layer token once.
- **Quiet updates.** `updater::stage_next_launch` and `replace_build` swap a
  verified release into place for the next start and keep the backup for the
  next start-up to delete; test
  `the_staged_update_is_in_place_for_the_next_start` covers the swap.
- **Mark, manifest, bench, features.** `mark::icon` fills the 64 px icon from
  a 4× sample grid with scanline spans; `kaelis.exe.manifest` (PerMonitorV2,
  longPathAware, Windows 10/11 supportedOS, asInvoker) is embedded through
  `kaelis.rc` (`1 24`) and listed in `build.rs`; `tools/bench.ps1` wraps the
  UIA lookup in a try/catch; `kaelis-gui` enables `Win32_System_Console`.
- **Local verification (2027-01-02).** MinGW-w64 gcc 16.2.0 + rustc 1.101.0
  GNU (`stable-x86_64-pc-windows-gnu`):
  - `cargo fmt --all --check`: pass.
  - `cargo test --workspace`: 320 passed, 0 failed, 6 ignored (182 api, 59 core,
    65 gui, 14 launcher).
  - `tools/check-mark.ps1`: pass (14 polygons).
  - clippy: not installed in the local toolchain; CI is the gate.

### Release record (released)

- Tag `v0.4.22` (lightweight) on `479dc7e`, pushed 2027-01-02.
- CI run `53302076070` (run #187: Site assets, Ubuntu, Windows, macOS):
  success. Earlier runs on `5331f5c` failed clippy (run 185) and Ubuntu
  dead-code checks (run 186); `c1dc34f` fixed clippy and `479dc7e` gated the
  tray-unavailable event to Windows.
- Release run `53303621033` (Linux, Windows, macOS universal, Publish): success.
  GitHub Release `507661919` "Kaelis v0.4.22" published 2027-01-02T13:44:43Z.
  Release body lifted from README `## What's new in 0.4.22` (1,288 chars).
- Assets: EXE 11,389,952 B `c989aaa1…`, setup 4,578,677 B `18ccd109…`, DMG
  12,759,307 B `661f020b…`, macOS ZIP 11,095,371 B `6beca659…`, deb 5,976,042 B
  `bbad3012…`, AppImage 7,760,376 B `4565a486…`, tar.gz 7,334,239 B
  `bf22eb0c…`, KAELIS-LINKS.txt 16,720 B `664fa819…`, SHA256SUMS.txt 615 B
  `b90d9e16…`.
- Compare with 0.4.21 (EXE 11,369,472 B): EXE +20,480 B (+0.18 %), setup
  +8,632 B (+0.19 %), DMG +12,173 B (+0.10 %), macOS ZIP +15,134 B (+0.14 %),
  deb +6,618 B (+0.11 %), AppImage +4,096 B (+0.05 %), tar.gz +8,356 B
  (+0.11 %). The size profile and library set are unchanged; the growth is the
  new text-edit code, tray host thread and manifest. No new benchmark was run.
- `tools/hydrate-site.ps1` hydrated two display sizes (EXE 10.9 MB, DMG
  12.2 MB) and all seven hashes at deploy time. Pages run `53305690216`
  (`workflow_dispatch` from Publish) succeeded on `479dc7e`; the live page
  shows v0.4.22 and EXE hash `c989aaa1…`. Commit of the hydrated fallbacks
  carries the same `site/index.html` values and `site/downloads/SHA256SUMS.txt`
  (615 B, matches the release copy). `/downloads/Kaelis.exe` and
  `/downloads/Kaelis-Setup.exe` return 404 (assets stay on Releases).
- Post-release commit `a262a04` (release record and hydrated fallbacks):
  Deploy site run `53333509562` success; CI run `53333509598` (Site assets,
  Windows, Ubuntu, macOS-15-intel) success. The live page matches the repo
  fallbacks slot for slot and its `downloads/SHA256SUMS.txt` equals the
  release copy. Backup `fuvji/kaelis-backup` main is at `a262a04` with tag
  `v0.4.22`.
- Latest release resolves `v0.4.22`.

## 0.4.21

- **Size-tuned release profile.** `[profile.release]` switches `opt-level` from
  3 to `"z"`, keeping `lto = "fat"`, `codegen-units = 1`, `panic = "abort"` and
  `strip = "symbols"`. `[profile.release.package.windows-sys]` overrides to
  `opt-level = 1` and 16 codegen units: the size-tuned single unit stalled
  rustc 1.100.1 on this host on both windows-sys crates (0.61.2 and 0.101.0).
  windows-sys is generated FFI declarations and fat LTO still optimizes the
  final link. No `.rs` code, UI or copy change; version 0.4.21 on the workspace,
  site version strings and llms.txt.
- **Published sizes (0.4.20 → 0.4.21).** EXE 17,692,672 → **11,369,472 B**
  (−6,323,200 B, −35.7 %; 0.4.19 was 17,193,984 B, so −5,824,512 B, −33.9 %),
  setup 6,276,629 → 4,570,045 B (−27.2 %), DMG 18,399,332 → 12,747,134 B
  (−30.7 %), macOS ZIP 16,374,899 → 11,080,237 B (−32.3 %), deb 8,121,624 →
  5,969,424 B (−26.5 %), AppImage 10,738,168 → 7,756,280 B (−27.8 %), tar.gz
  10,649,724 → 7,325,883 B (−31.2 %).
- **Local verification (2026-12-31).** Portable MinGW-w64 + rustc 1.100.1 GNU:
  - `cargo fmt --all --check`: pass.
  - `cargo clippy --workspace --all-targets -- -D warnings`: pass.
  - `cargo test --workspace`: 316 passed, 0 failed, 6 ignored (181 api, 59 core,
    62 gui, 14 launcher).
  - `tools/check-mark.ps1`: pass (14 polygons).
  - Local `cargo build --release -p kaelis-launcher` did not complete: rustc
    1.100.1 stalled on the two windows-sys crates with `opt-level = "z"` and
    one codegen unit, which is why the per-package override exists. CI run
    `53019998497` then built release on Windows, Ubuntu and macOS-15-intel.
- **Bench, published EXEs, five runs, same host, `tools/bench.ps1`**
  (2026-12-31):
  - 0.4.19 EXE 17,193,984 B `1d0b0a5c…`: CLI 59.9 ms (p95 86.4), empty
    141.5 ms, WS 13.1 MB, private 90.2 MB, 402 handles, idle 0.00 %; 200 jars
    138.7 ms, WS 14.3 MB, private 90.8 MB, 401 handles, idle 0.00 %.
  - 0.4.20 EXE 17,692,672 B `a25fabfb…`: CLI 62.0 ms (p95 87.2), empty
    144.5 ms, WS 16.2 MB, private 90.6 MB, 411 handles, idle 0.00 %; 200 jars
    145.7 ms, WS 31.8 MB, private 90.7 MB, 401 handles, idle 0.00 %.
  - 0.4.21 EXE 11,369,472 B `4531fea7…`, three runs: CLI 62.1 / 62.9 / 62.2 ms
    (p95 101.5 / 96.0 / 94.8); private 90.3–90.5 MB empty, 90.9–91.1 MB heavy;
    402–414 handles; idle 0.00 % on every run; working set 14.4–15.9 / 15.0–16.5
    MB. Across the three runs, empty-window medians were 220.5 / 329.2 / 300.4
    ms and 200-jar medians 150.0 / 154.0 / 472.6 ms. Clean samples were
    141.5–157.6 ms, close to 0.4.19's 141.5 ms and 0.4.20's 144.5 ms; other
    samples reached 300–622 ms because another cargo build ran on the host
    during the runs, so the medians are not comparable. CLI, memory and idle
    are flat within noise; the real win is
    binary size (−35.7 % vs 0.4.20, −33.9 % vs 0.4.19). No speedup claim.
  - Local MinGW GNU rows stay separate: 0.4.19 62.3 ms CLI / 151.2 ms empty /
    17,381,888 B; 0.4.20 61.8 ms / 149.0 ms / 18,464,768 B.

### Release record (released)

- Tag `v0.4.21` (lightweight) on `2b01c67`, pushed 2026-12-31.
- CI run `53019998497` (Site assets, Ubuntu, Windows, macOS-15-intel): success.
- Release run `53022037473` (Linux, Windows, macOS, Publish): success. GitHub
  Release `505755003` "Kaelis v0.4.21" published 2026-12-31T19:25:52Z. All seven
  artifacts matched the release SHA256SUMS on a fresh download.
- Assets: EXE 11,369,472 B `4531fea7…`, setup 4,570,045 B `4999a23a…`, DMG
  12,747,134 B `396cab81…`, macOS ZIP 11,080,237 B `50e36919…`, deb 5,969,424 B
  `f2a74383…`, AppImage 7,756,280 B `106e23dc…`, tar.gz 7,325,883 B `9a725a9d…`,
  KAELIS-LINKS.txt 16,720 B `95dd204d…`, SHA256SUMS.txt 615 B `e624dfc3…`.
- `tools/hydrate-site.ps1` hydrated two display sizes (DMG 12.2 MB, macOS ZIP
  10.6 MB) and all seven hashes; commit `007697c` carries the hydrated
  `site/index.html` and `site/downloads/SHA256SUMS.txt`.
- Private full-source mirror: **`fuvji/kaelis-backup`** (private, full history
  and tags; created 2026-12-30). The public `fuvji/kaelis` stays public because
  Releases and Pages serve the binaries and site.
- 0.4.17 tag `a02b1dd`; CI run `48938582808` passed; release assets: EXE
  17,188,864 B `e96f8b60…`, setup 6,034,482 B `516a9985…`, DMG 17,610,900 B
  `256ea0de…`, macOS ZIP 15,496,684 B `435ffc3d…`, deb 8,444,660 B `a45d57df…`,
  AppImage 11,147,768 B `2fe171be…`, tar.gz 11,145,628 B `f1e980b6…`.

## 0.4.20

- **Dependencies on current releases.** `zip` 2 → 9.10.1, `tray-icon` 0.19 →
  0.29, `rfd` 0.15 → 0.18 (feature `tokio` dropped, `xdg-portal` kept),
  `resvg` 0.48.1 → 0.51 (features `text`, `fontdb`), `qrcode` 0.14 → 0.15,
  `base64` 0.22 → 0.23, `sha1` 0.10 → 0.11, `sha2` 0.10 → 0.11, `md-5` 0.10 →
  0.11, `windows-sys` 0.61 → 0.101 in all four crates. `cargo update` moved
  `tokio` 1.54.1 → 1.55.1, `rustls` 0.23.46 → 0.23.49, `mio` 1.2.4 → 1.2.6,
  `webbrowser` 1.2.7 → 1.2.9, `serde`/`serde_json`, `zip`-related compression
  crates and other compatible packages. Lock packages 634 → 625. Six Dependabot
  PRs (#1–#6) are superseded by this release.
- **Code changes.** zip 9 returns `ZipFile::name()` as a result: foreign
  instance import, `.mrpack` install, portable import, mod metadata and native
  extraction propagate or skip a non-UTF-8 entry name. resvg 0.51 renders SVG
  text through `FontdbResolver` over the same lazily loaded system font
  database (`render_svg_artwork` in `kaelis-gui/src/lib.rs`).
- **Deferred on purpose.** `eframe`/`egui` stay on 0.28 (0.38 moves the App
  trait to a root-UI `ui` plus hidden-window `logic` split, brings wgpu 30 and
  needs Rust 1.95); `reqwest` stays on 0.12 (0.13 moves trust checks to
  rustls-platform-verifier and needs an explicit crypto provider). Both are
  roadmap items.
- **Toolchain and CI.** CI and release pin Rust 1.100.1 (was 1.89.0) because
  tray-icon 0.29 and rfd 0.18 need Rust 1.92 or newer. Action bumps:
  `checkout` v7, `upload-artifact` v7, `download-artifact` v8,
  `configure-pages` v6, `upload-pages-artifact` v5, `deploy-pages` v5. tray-icon
  0.29 drops the X11/XDo path, so `libxdo-dev` is gone from CI and release apt
  installs and all Linux docs.
- **Version strings.** `Cargo.toml` 0.4.20 (workspace), `Cargo.lock` four
  kaelis packages 0.4.20, `site/index.html` `softwareVersion` and footer
  `Kaelis · v0.4.20`, `site/llms.txt`, `site/sitemap.xml` `lastmod`
  2026-12-31, README badge and `## What's new in 0.4.20`, CHANGELOG
  `## 0.4.20` (absorbs the earlier `## Unreleased` mark-check entry).
- **Local verification (2026-12-31).** Portable MinGW-w64 (gcc 16.2.0) +
  rustc 1.100.1 GNU:
  - `cargo fmt --all --check`: pass.
  - `cargo clippy --workspace --all-targets -- -D warnings`: pass.
  - `cargo test --workspace`: 316 passed, 0 failed, 6 ignored (181 api, 59 core,
    62 gui, 14 launcher).
  - `powershell -File tools/check-mark.ps1`: pass (mark untouched).
  - `cargo build --release -p kaelis-launcher`: pass, 18,464,768 B local
    binary (sha256 `a013a4e3…`), up 1,082,880 B from 0.4.19's 17,381,888 B.
  - `tools/bench.ps1 -Exe target/baseline-0.4.19.exe -Runs 5` (baseline,
    sha256 `9c0ccdf4…`): CLI 62.3 ms (p95 85.3), empty window 151.2 ms, WS
    15.7 MB, private 89.9 MB, 401 handles, idle 0.00 %; 200 jars window
    151.1 ms, WS 13.1 MB, private 90.8 MB, 401 handles, idle 0.00 %.
  - `tools/bench.ps1 -Exe target/after-0.4.20.exe -Runs 5`: CLI 61.8 ms (p95
    100.7, first sample cold), empty window 149.0 ms (first run cold 2,016 ms),
    WS 14.6 MB, private 90.1 MB, 401 handles, idle 0.00 %; 200 jars window
    149.1 ms (one 338 ms spike), WS 16.8 MB, private 91.0 MB, 402 handles,
    idle 0.00 %. Startup, memory and idle are flat within noise; the only real
    delta is +1.08 MB binary size. No speedup is claimed.

### Release record (released)

- Tag `v0.4.20` (lightweight) on `aed9ff6`, pushed 2026-12-31.
- CI run `53009131427` (Site assets, Ubuntu, Windows, macOS-15-intel):
  success. macOS compiled and tested the eframe 0.28 / objc2 0.4.1 stack on
  Rust 1.100.1.
- Release run `53012765945` (Linux, Windows, macOS, Publish): success.
  GitHub Release `505699454` "Kaelis v0.4.20" published 2026-12-31T18:21:18Z.
  All seven artifacts matched the release SHA256SUMS on a fresh download.
- Assets: EXE 17,692,672 B `a25fabfb…`, setup 6,276,629 B `b4643801…`, DMG
  18,399,332 B `81e5200f…`, macOS ZIP 16,374,899 B `02751079…`, deb
  8,121,624 B `c650d5bb…`, AppImage 10,738,168 B `7b608a57…`, tar.gz
  10,649,724 B `ef2cddc0…`, KAELIS-LINKS.txt 16,720 B `c08ad270…`,
  SHA256SUMS.txt 615 B `fa7d8d54…`.
- Published EXE is 17,692,672 B, 498,688 B (+2.9 %) above the published 0.4.19
  EXE (17,193,984 B); the local MinGW GNU step is +1,082,880 B. The A/B rule
  asks for a lighter, faster or lower-use build, so the next round must win
  this size back.
- `tools/hydrate-site.ps1` hydrated two display sizes (DMG 17.5 MB, macOS ZIP
  15.6 MB) and all seven hashes; commit `26784ec` carries the hydrated
  `site/index.html` and `site/downloads/SHA256SUMS.txt`. The live page shows
  `Kaelis · v0.4.20`, EXE 16.9 MB and hash `a25fabfb…`.
- Six Dependabot PRs (#1–#6) closed with a comment that points at v0.4.20.

## 0.4.19

- **Aurora crystal v2.** `crates/kaelis-gui/src/mark.rs` now paints 14 convex
  facets: ice and sky crown, Kaelis blue and aurora teal shoulders, a bright
  mint and ice core, and violet and indigo toward the tip, still on a
  transparent canvas with no plate. `tools/make-brand-assets.ps1` and
  `site/assets/kaelis-mark.svg` hold the same 16 points and 14 polygons; the
  header and footer inline SVGs in `site/index.html` copy them. Regenerated:
  `assets/kaelis-mark.png`
  (1024 px), `assets/kaelis.ico` (9 sizes), `site/assets/kaelis-mark-192.png`,
  `kaelis-mark-512.png`, `kaelis-touch.png`, `og-kaelis.jpg` (1200×630).
- **Mark drift check.** `tools/check-mark.ps1` parses the 14 facets (points and
  fill colours, in order) from `mark.rs` (canonical), `make-brand-assets.ps1`,
  `site/assets/kaelis-mark.svg` and both inline SVGs in `site/index.html`, then
  compares every facet. It needs no Rust build; the CI "Site assets" job runs
  `pwsh -NoProfile -File tools/check-mark.ps1` after the version check. A
  changed point, order, facet count or colour fails the push; commented-out
  lines are ignored, and SVG formatting (attribute order, `62.0`, uppercase
  hex) is normalized.
- **Above normal priority.** `crates/kaelis-api/src/power.rs` promotes a
  launched JVM with one `SetPriorityClass(ABOVE_NORMAL_PRIORITY_CLASS)` call.
  `PriorityClass` is now `AboveNormal | Unchanged`; the Realtime and High paths
  are gone. EcoQoS opt-out and the 0.5 ms timer stay. README feature row, site
  tick and FAQ, `llms.txt` and launch comments updated. No new benchmark: the
  priority change is not claimed as a speedup.
- **Fresh captures and film.** Seven app views re-taken at 1080×700 from the
  local 0.4.19 build (status bar reads `Kaelis 0.4.19`, header card and About
  card show the new mark). `tools/build-film.ps1` rebuilt
  `site/media/kaelis-intro.mp4` (1920×1080, 60 fps, 25.9 s, 5.34 MB, AAC score
  reused), poster and captions.
- **Local verification (2026-12-30).** Portable MinGW-w64 + rustc 1.100.1 GNU:
  - `cargo fmt --all --check`: pass.
  - `cargo clippy --workspace --all-targets -- -D warnings`: pass.
  - `cargo test --workspace`: 316 passed, 0 failed, 6 ignored (181 api, 59 core,
    62 gui, 14 launcher); the priority test asserts the child receives
    `ABOVE_NORMAL_PRIORITY_CLASS`, and the mark tests assert 14 convex facets in
    the scene.
  - `cargo build --release -p kaelis-launcher`: pass, 17,381,888 B local binary.

### Release record (released)

- Tag `v0.4.19` (lightweight) on `09af308`, pushed 2026-12-30 (10:25Z).
- CI run `52728423973` (Site assets, Windows, Ubuntu, macOS-15-intel):
  success, 10:24:58Z. The docs-only commit `4e9c2d4` run `52724351545` failed
  only because its macOS-15-intel job was cancelled at the 15-minute mark;
  Ubuntu, Windows and Site assets passed.
- Release run `52730432189` (Linux 10:30:57Z, Windows 10:35:35Z, macOS
  11:01:47Z, Publish 11:02:18Z): success. GitHub Release "Kaelis v0.4.19"
  published 2026-12-30T11:02:14Z. All seven artifacts matched the release
  SHA256SUMS on a fresh download.
- Assets: EXE 17,193,984 B `1d0b0a5c…`, setup 6,050,744 B `7877f4e0…`, DMG
  17,721,707 B `82ebd2f1…`, macOS ZIP 15,606,872 B `02fe48de…`, deb 8,444,454 B
  `1c8a8618…`, AppImage 11,164,152 B `e69633a5…`, tar.gz 11,145,758 B
  `237031f2…`, KAELIS-LINKS.txt 16,720 B `34ef3efe…`, SHA256SUMS.txt 615 B
  `63ad650a…`.
- `tools/hydrate-site.ps1` hydrated two display sizes (DMG 16.9 MB, macOS ZIP
  14.9 MB) and all seven hashes; `site/downloads/SHA256SUMS.txt` matches the
  release copy.
- Local Windows install: `Kaelis-Setup.exe /S` installed `Kaelis.exe` with the
  release hash `1d0b0a5c…`, rewrote the Desktop and Start menu shortcuts, and
  set registry `DisplayVersion` 0.4.19. Extracted icons from the pinned,
  Desktop and Start menu shortcuts, `Kaelis.exe` and `Uninstall.exe` all show
  the 14-facet mark. `SHChangeNotify` was sent and the pinned shortcut was
  rewritten; this host has no `ie4uinit.exe`.
- Post-release audit fixes: the page footer SVG still held the old six-facet
  block and now repeats the 14-facet mark (header and footer match
  `kaelis-mark.svg`); the priority wording in README, site FAQ, `power.rs` and
  `launch.rs` says Above normal is "less likely to starve" the shell, audio or
  input than Realtime or High; the in-game heading reads "The game gets a
  clear lead"; `CHANGELOG.md` names the site footer. The GitHub Release body was
  re-synced from README "What's new in 0.4.19".
- Deploy of `4339fc4`: the push-triggered Pages run `52738662397` failed at the
  deploy step ("Multiple artifacts named github-pages" after a failed-job
  rerun); a fresh `workflow_dispatch` run `52738949445` deployed success. The
  live page shows two matching 14-polygon blocks (header and footer), no old
  colours, the softened FAQ and v0.4.19. CI run `52736863584` for `0cfbf94`
  was superseded by `4339fc4`.

## 0.4.18

- **Aurora crystal mark.** `crates/kaelis-gui/src/mark.rs` paints six convex
  facets fed by one polygon geometry; `tools/make-brand-assets.ps1` regenerated
  `assets/kaelis-mark.png`, `assets/kaelis.ico`, `site/assets/kaelis-mark*.png`,
  `kaelis-touch.png`, `og-kaelis.jpg`; `site/assets/kaelis-mark.svg` holds the
  same six polygons.
- **Compact window.** `DEFAULT_WINDOW_SIZE = [960.0, 600.0]`,
  `MIN_WINDOW_SIZE = [720.0, 300.0]` in `kaelis-launcher/src/main.rs`; sidebar
  164 pt, rail 50 pt, margins 10/8, panel top 10. `run_gui` reads
  `load_settings()` once and passes `LauncherSettings` into `KaelisApp::new`.
- **Sidebar brand plate removed.** No logo or KAELIS text above the tabs; the
  Overview and Settings/About cards keep the mark.
- **Content cleanup.** `mod_refine`, `MOD_REFINE_ID`, `reset_filters` and the
  "Filter these results" bar are deleted. Sort moved to a `Sort: <label>`
  menu in the Options row. Labels, hints, empty states, drop-overlay text,
  account rows, account footer and release summary are shorter. Mod search
  debounce is 120 ms (was 200 ms).
- **Screenshot mode.** Tooltips are disabled while `KAELIS_SCREENSHOT` is set so
  captures never include a stray hover tooltip.
- **Site.** Full rewrite of `site/index.html`: full-bleed `scene-hero.jpg`
  hero, showcase frame, two split feature cards, ten compact feature cards,
  benchmark lab (unchanged data and JS), 6 real in-game Minecraft screenshots
  from minecraft.net (`scene-hero/castle/trial/nether/mineshaft/siege.jpg`,
  credited under the gallery) + 7 re-captured 1080×700 app views, film,
  developer card (`assets/fuvji.jpg`, "fuvji · epufk"), downloads/checksums
  with all `data-release` slots, automation, support, FAQ, footer v0.4.18.
  `manifest.webmanifest`, `llms.txt` and `sitemap.xml` updated.
- **Film.** `tools/build-film.ps1` rebuilt `site/media/kaelis-intro.mp4`
  (1920×1080, 60 fps, 25.9 s, 5.1 MB, AAC score kept from the old master),
  new poster and the same caption timing.
- **Local verification (2026-12-29/30).** Portable MinGW-w64 (gcc 16.2.0 UCRT)
  added to PATH on top of rustc 1.100.1 GNU:
  - `cargo fmt --all --check`: pass.
  - `cargo test --workspace`: 316 passed, 0 failed, 6 ignored (181 api, 59 core,
    62 gui, 14 launcher) — run twice, before and after the last small edits.
  - `cargo check -p kaelis-gui`: pass.
  - `cargo build --release -p kaelis-launcher`: pass, 17,379,328 B local binary.
  - `tools/bench.ps1 -Exe target/release/kaelis.exe -Runs 5`: CLI 67 ms (p95
    89 ms); empty window 169 ms, WS 12.9 MB, private 90.1 MB, 401 handles;
    200 jars window 164 ms, WS 14.6 MB, private 90.8 MB, 401 handles;
    0.00% idle CPU on both. This is a MinGW GNU row and stays separate from the
    0.4.15 MSVC row (60 / 159 / 158 ms, 90.5/91.1 MB). No speedup is claimed.
  - `cargo clippy --workspace --all-targets -- -D warnings`: pass after the
    clippy component was added and `visible_mod_indices` was rewritten with
    `rows.get(index)?` (first CI run failed Lints on Windows and Ubuntu for
    that `question_mark` lint). CI pins Rust 1.89; local clippy is 1.100.1.
- **Captures.** Seven app views re-taken at 1080×700 from the local 0.4.18
  build with `KAELIS_DATA_DIR` pointing at a temp fixture (instance "Skyblock
  Lab", accounts Nolch/Builder/Steve). `KAELIS_SCREENSHOT_FRAME=3000` lets the
  Modrinth/CurseForge and Mojang lists settle before the grab. No user data
  was read or changed.
- **Site checks mirrored from CI:** version greps, local link resolution (0
  missing), seven release download URLs, 14 `data-release` slots (one each),
  manifest JSON, JSON-LD JSON, inline JS parse, 14 lightbox triggers, sitemap
  shape. Headless preview: desktop 1440×900 and mobile 390×844, no horizontal
  overflow, picker switches platform hrefs, lightbox opens with title/meta.

### Release record (released)

- Tag `v0.4.18` (lightweight) on `aa65a83`, pushed 2026-12-30.
- CI run `52646112234` (Site assets, Windows, Ubuntu, macOS-15-intel):
  success. Earlier run `52645196962` failed the `question_mark` clippy lint and
  was superseded by `aa65a83`.
- Release run `52647927346` (Linux 00:49:51Z, Windows 00:51:22Z, macOS 01:17:18Z,
  Publish 01:17:45Z): success. GitHub Release "Kaelis v0.4.18" published
  2026-12-30T01:17:41Z. All seven artifacts matched the release SHA256SUMS on a
  fresh download.
- Assets: EXE 17,191,936 B `b54916fc…`, setup 6,040,582 B `29c5a8a8…`, DMG
  17,636,694 B `3a22bee3…`, macOS ZIP 15,522,742 B `5e3829ad…`, deb 8,444,082 B
  `b1ef61a7…`, AppImage 11,160,056 B `9ecd514a…`, tar.gz 11,146,045 B
  `c0d42492…`.
- `tools/hydrate-site.ps1` hydrated every page size/hash slot from the
  downloaded release files; `site/downloads/SHA256SUMS.txt` matches the release
  copy.
- Local Windows install: installed `Kaelis.exe` matches the release hash; the
  new `Kaelis-Setup.exe /S` replaced the old `Uninstall.exe` icon and registry
  version (now 0.4.18) and rewrote the shortcuts. This host has no
  `ie4uinit.exe`, so the shell was only notified (`SHChangeNotify`) and the
  pinned shortcut re-touched; sign out or restart Explorer if an old icon is
  still visible.
- Post-release commits `ac478cb` and `4985a0e` deployed to Pages; the GitHub
  Release body was re-synced from README "What's new in 0.4.18". CI run
  `52720312868` was cancelled when `4985a0e` superseded it. CI run `52722350018`
  (for `4985a0e`) passed Site assets, Ubuntu and Windows verify; its
  macOS-15-intel job was later cancelled at the 15-minute mark; the 0.4.19 run
  `52728423973` passed all four jobs.
- Private mirror `fuvji/kaelis-backup` (private) re-mirrored after the release
  record commit.

## Bench

- Published EXEs, five runs, same host, 2026-12-31: 0.4.19 CLI 59.9 ms / empty
  141.5 ms / 200 jars 138.7 ms / private 90.2/90.8 MB / idle 0.00 % / EXE
  17,193,984 B; 0.4.20 62.0 ms / 144.5 ms / 145.7 ms / 90.6/90.7 MB / 0.00 % /
  17,692,672 B; 0.4.21 62.1 ms (three runs 62.1–62.9) / private 90.4/91.0 MB /
  0.00 % / EXE 11,369,472 B. 0.4.21 window medians were polluted by another
  build on the host (clean samples 141.5–157.6 ms); startup, memory and idle
  are flat, size is −35.7 % vs 0.4.20 and −33.9 % vs 0.4.19. Details in the
  0.4.21 section.
- 2026-12-31, five runs, same host, local MinGW GNU builds, 0.4.19 baseline →
  0.4.20: CLI 62.3 → 61.8 ms (p95 85.3 → 100.7 ms, one cold first sample),
  empty window 151.2 → 149.0 ms, 200 jars 151.1 → 149.1 ms, working set
  15.7/13.1 → 14.6/16.8 MB, private 89.9/90.8 → 90.1/91.0 MB, 401/402 handles,
  0.00 % idle on both. Flat within noise; the only real delta is +1,082,880 B
  binary size. Stays separate from the 0.4.15 MSVC row.
- 0.4.18 row (2026-12-29, MinGW GNU): 67 ms CLI, 169 ms empty, 164 ms heavy,
  12.9/14.6 MB working-set, 90.1/90.8 MB private, 0.00 % idle.
- `tools/bench.ps1`, five runs, 2026-12-11, 0.4.15 MSVC local build: 60 ms CLI
  (p95 65 ms), 159 ms warm empty window, 158 ms with 200 jars, 90.5/91.1 MB
  private, 0.00 % idle. 0.4.14 control: 62 ms, 422 ms empty, 539 ms heavy,
  91.1/91.8 MB.
- Historical `bench-lite` memory is still the real measured win: 86.6 MB on
  0.3.7 to 18.9 MB on 0.4.6. The site labels the 297 ms / 18.9 MB hero figures
  as the 0.4.6 bench-lite run.
- The 0.4.13 interleaved startup audit remains a separate dataset: 568.6 /
  508.3 / 498.7 ms median for 0.4.10 / 0.4.11 / 0.4.12.

## Site

- One inline document, no third-party request, no analytics. No fixed background
  blobs, vault graph or grain layer in 0.4.18.
- Smart picker and direct rows cover Windows EXE/setup, macOS DMG/ZIP and Linux
  `.deb`/AppImage/`tar.gz`. No Windows ZIP.
- The committed size/hash fallbacks hold the hydrated v0.4.22 digests.
- Six real Minecraft screenshots from minecraft.net replaced the generated
  scenes; the gallery credits Mojang Studios.
- The 26 s film, poster and captions were rebuilt from the new captures and the
  aurora mark (`tools/build-film.ps1`); the ambient score was carried over from
  the old master.

## Environment

- This host has rustup toolchain `stable-x86_64-pc-windows-gnu` (rustc 1.100.1,
  rustfmt now installed) and no system linker. A portable MinGW-w64 tree was
  unpacked to the temp folder for this pass; it is not part of the repo.
- Obsidian vault: `C:\Users\Admin\Documents\Obsidian Vault`, brain at
  `01-Projects/Kaelis/Brain`. Sync with the explicit `-VaultPath` argument.
- The GitHub app is connected as `github_ortol-downby` (fuvji). Git has a
  cached GitHub credential; keep it out of notes and commits.

## Dependencies

- CI and release pin Rust **1.100.1**, the same compiler local builds use
  (moved from 1.89.0 in 0.4.20 for tray-icon 0.29 and rfd 0.18, Rust 1.92
  MSRV). The workspace minimum stays 1.85.
- Every crate outside `eframe`/`egui` 0.28 and `reqwest` 0.12 is on its current
  release; `Cargo.lock` has 625 packages (was 634). `reqwest` uses rustls only;
  `socket2` pinned at 0.4.10; `libc` is Unix-only.
- The six Dependabot PRs (#1–#6) are superseded by 0.4.20 and closed.

## Open

- Migrate `eframe`/`egui` 0.28 → 0.38 (root-UI `App::ui` plus hidden-window
  `App::logic`, wgpu 30, Rust 1.95 MSRV) with a size and startup measurement.
- Migrate `reqwest` 0.12 → 0.13 (explicit rustls crypto provider,
  rustls-platform-verifier trust) with a network verification.
- Same-toolchain comparison (0.4.15/0.4.17/0.4.18/0.4.19/0.4.20) if a speed
  claim is ever wanted; 0.4.20 is flat, and the 0.4.19 priority change was not
  benchmarked. A frame-pacing check of Above normal is still open.
- Run one real version switch on a test instance (not user data).
- Confirm a second Content search replaces the first page in the running app.
- Windows 10 `SetWindowRgn` rounded region still needs a real desktop check.
- No competitor benchmark was run. Do not call Kaelis top-1 on any axis.
- A tray-restore click on the published EXE is still a manual check.

## Links

- [[Kaelis Brain]]
- [[Kaelis Build And Release]]
- [[Kaelis Roadmap]]
