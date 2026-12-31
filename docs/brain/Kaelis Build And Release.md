---
type: reference
summary: How to verify, version, tag, package, publish and sync Kaelis.
project: Kaelis
created: 2026-11-10
last_touched: 2026-12-30
title: Kaelis Build And Release
tags:
  - kaelis
  - release
  - build
status: active
updated: 2026-12-30
---

# Kaelis Build And Release

## Local checks

```bash
cargo fmt --all --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release -p kaelis-launcher
powershell -NoProfile -File tools/check-mark.ps1
```

`tools/check-mark.ps1` compares the 14 mark facets (points and fill colours)
across `crates/kaelis-gui/src/mark.rs` (canonical), `tools/make-brand-assets.ps1`,
`site/assets/kaelis-mark.svg` and both inline SVGs in `site/index.html`. The CI
"Site assets" job runs it with `pwsh`, so a drifted copy fails the push.

Linux also needs `libgtk-3-dev`, `libayatana-appindicator3-dev`,
`libxkbcommon-dev`, `libwayland-dev`, `libx11-dev`.

> [!warning] The compile gate
> This Windows host runs rustc 1.100.1 GNU with a portable MinGW-w64 tree in
> the temp folder (not part of the repo). GitHub CI, pinned to Rust 1.100.1, is
> still the independent compile, lint and test gate and the only source of
> published binaries. Do not call a local build green when nothing was compiled.

## Version contract

- One source: `[workspace.package].version` in `Cargo.toml`.
- Packaging scripts read that root manifest.
- `README.md` must carry `## What's new in <version>`; the release job lifts that
  exact section into the GitHub release body.
- `CHANGELOG.md` carries the durable history.
- Current line: **0.4.x**. Released: **0.4.20**. Next bump only when launcher
  code changes; a web-only, CI-only or brain-only pass invents no version.

## Release flow

1. Commit and push `main`; wait for CI.
2. `git tag v<version>` and push the tag.
3. Release workflow builds Windows, macOS universal and Linux; publishes:
   `Kaelis.exe`, `Kaelis-Setup.exe`, macOS ZIP/DMG, Linux tar/deb/AppImage,
   `KAELIS-LINKS.txt`, `SHA256SUMS.txt`. Windows setup is optional, per-user
   NSIS; the portable ZIP stays retired.
4. Publish job dispatches the Pages deploy. macOS uses `macos-26-intel`, the
   current Intel image, because it acquires a runner more reliably than the
   legacy `macos-15-intel` pool and still builds both Rust targets.
5. If `deploy-pages` reports “Found 0 artifact(s)” after a successful
   `upload-pages-artifact` step, re-run once; if it repeats, dispatch
   `pages.yml` again. A fresh run creates the missing artifact and succeeded
   for 0.4.10 after two failed attempts on the original run.
6. 0.4.13 published all nine release assets from run 43878890033 (CI
   43876875057 and the Pages deploy 43891527260 are green on `e0f314e`). The
   Windows EXE is 17,098,752 B and the setup 6,012,830 B. The live page and its
   `downloads/SHA256SUMS.txt` carry 0.4.13.
7. Commit the hydrated fallbacks back into `site/index.html` and
   `site/downloads/SHA256SUMS.txt`. Pages hydrates at deploy time, but the repo
   copy is what a local preview and a no-JavaScript reader see; leaving it a
   release behind is how the two copies disagree.

## Toolchain pin

CI and release pin Rust **1.100.1** (`toolchain: 1.100.1` in both workflows).
0.4.20 moved the pin from 1.89.0 because tray-icon 0.29 and rfd 0.18 require
Rust 1.92 or newer. `eframe` stays on 0.28 (`winit` 0.29, `objc2` 0.4.1); the
macOS CI job is the compile gate for that stack on 1.100.1. Keep the Windows
packaging `-Toolchain` argument on the same version.

Release profile (0.4.21): `[profile.release]` uses `opt-level = "z"`,
`lto = "fat"`, `codegen-units = 1`, `panic = "abort"` and
`strip = "symbols"`. `[profile.release.package.windows-sys]` overrides to
`opt-level = 1` with 16 codegen units: rustc 1.100.1 stalls on this host when
the giant generated windows-sys bindings build in one size-tuned unit. Keep
that override when touching the profile.

## Verify

- release `latest` resolves the new tag (v0.4.13 verified);
- downloaded `Kaelis.exe` and all six other artifacts match `SHA256SUMS.txt`
  (0.4.13 digests recorded in [[Kaelis Current State]]);
- live page shows the version and hydrated hashes (0.4.13 verified);
- the committed `site/index.html` hash slots and `site/downloads/SHA256SUMS.txt`
  match that release (corrected 2026-11-29);
- `/downloads/Kaelis.exe` is 404 on Pages (binaries live on Releases);
- on Windows 11, `DwmGetWindowAttribute(hwnd, 33)` returns 2 and the desktop
  capture shows the rounded clip; on Windows 10 the `SetWindowRgn` fallback
  draws the rounded region (compiled, not yet confirmed on a Windows 10 desktop);
- no `.rs`, `.toml`, `.lock` or sourcemap is present in `site/` or assets.

## Pages

Static site lives in `site/`. The workflow fetches release binaries only to hash
them, then deletes the binaries before upload. `tools/hydrate-site.ps1` rewrites
sizes/hashes. `site/downloads/KAELIS-LINKS.txt` is generated and ignored; do not
force-add it. Keep the page dependency-free.

## Brain sync

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File tools/sync-brain.ps1 -VaultPath "<vault>" -Subfolder "01-Projects/Kaelis/Brain"
```

On this host the vault is `C:\Users\fuvji\Documents\Obsidian Vault`, so the
synced copy lives in `01-Projects/Kaelis/Brain`. `KAELIS_VAULT` is unset.

## Links

- [[Kaelis Benchmark Protocol]]
- [[Kaelis Web System]]
- [[Kaelis Current State]]
