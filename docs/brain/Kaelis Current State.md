---
type: reference
summary: Current Kaelis release, repo, site, dependency and open-item snapshot.
project: Kaelis
created: 2026-11-10
last_touched: 2026-12-30
title: Kaelis Current State
tags:
  - kaelis
  - state
status: active
updated: 2026-12-30
---

# Kaelis Current State

> [!info] Snapshot
> Current release **v0.4.18** (2026-12-30). Aurora crystal mark everywhere, a
> compact 960×600 default window (minimum 720×300), no brand plate above the
> menu bar, no "Filter these results" bar, one settings read per start, a
> 120 ms search debounce, shorter in-app copy, refreshed app captures and a new
> Horizon-inspired single-page site with real Minecraft screenshots and a
> fuvji · epufk developer card.

## Repo

- Working branch `main`, based on `75c341f` (v0.4.17, 2026-12-12).
- Private full-source mirror: **`fuvji/kaelis-backup`** (private, full history
  and tags; created 2026-12-30). The public `fuvji/kaelis` stays public because
  Releases and Pages serve the binaries and site.
- 0.4.17 tag `a02b1dd`; CI run `48938582808` passed; release assets: EXE
  17,188,864 B `e96f8b60…`, setup 6,034,482 B `516a9985…`, DMG 17,610,900 B
  `256ea0de…`, macOS ZIP 15,496,684 B `435ffc3d…`, deb 8,444,660 B `a45d57df…`,
  AppImage 11,147,768 B `2fe171be…`, tar.gz 11,145,628 B `f1e980b6…`.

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
  (for `4985a0e`) passed Site assets, Ubuntu and Windows verify; the
  macOS-15-intel verify job was still in progress at 09:45Z — check its result.
- Private mirror `fuvji/kaelis-backup` (private) re-mirrored after the release
  record commit.

## Bench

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
- The committed size/hash fallbacks hold the hydrated v0.4.18 digests.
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

- CI and release pin Rust **1.89.0**. The workspace minimum stays 1.85.
- `reqwest` uses rustls only; `socket2` pinned at 0.4.10. `libc` is Unix-only.
- Six Dependabot PRs remain open and unmerged (#1–#6); 0.4.18 ships without
  them.

## Open

- Merge the six green Dependabot PRs with a later version bump.
- Same-toolchain 0.4.15/0.4.18 or 0.4.17/0.4.18 comparison if a speed claim is
  ever wanted.
- Run one real version switch on a test instance (not user data).
- Confirm a second Content search replaces the first page in the running app.
- Windows 10 `SetWindowRgn` rounded region still needs a real desktop check.
- No competitor benchmark was run. Do not call Kaelis top-1 on any axis.
- A tray-restore click on the published EXE is still a manual check.

## Links

- [[Kaelis Brain]]
- [[Kaelis Build And Release]]
- [[Kaelis Roadmap]]
