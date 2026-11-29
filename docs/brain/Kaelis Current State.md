---
type: reference
summary: Current Kaelis release, repo, site, dependency and open-item snapshot.
project: Kaelis
created: 2026-11-10
last_touched: 2026-11-29
title: Kaelis Current State
tags:
  - kaelis
  - state
status: active
updated: 2026-11-29
---

# Kaelis Current State

> [!info] Snapshot
> Latest release **v0.4.14** (2026-11-29); product page live; workspace version
> **0.4.14**. Editing an instance's Minecraft version or loader now re-resolves
> its mods, resource packs and shader packs for the target and disables what has
> no build; the shell asks DWM for the acrylic backdrop and rounds one notch
> further. Feature release: the Windows EXE grew 43,520 B and no new speed claim
> was measured.

## Repo

- Branch `main` at `d901eca`; `origin/main` is level with it (0 ahead, 0 behind).
- Latest tag: `v0.4.14` at `d901eca` (2026-11-29); release published
  2026-11-29 13:43 UTC.
- CI run 46264954678 green on the branch and 46265816529 green on `main`
  (Formatting, Lints, Tests, release build, packaging, Ubuntu/Windows/macOS);
  Release run 46266988711 green; Pages deploy run 46265816498 green from the
  `main` push.
- Release: https://github.com/fuvji/kaelis/releases/tag/v0.4.14
- Nine published assets, sizes and SHA-256 from the release API:
  - `Kaelis.exe` 17,142,272 B,
    `af8d3c37031642de834a939ca1dd84ac9149789345ea6bd1c73118ef99ef7e43`
  - `Kaelis-Setup.exe` 6,023,800 B,
    `010b91960eb818c55f360b93f47150a21129c3efe366b9bf398d27d4654eeafa`
  - macOS DMG 17,580,651 B,
    `d3939a003e7baff50a5b3b2dcc327ed8c2b42dcd1a0f2112c9a12b2499a35fd3`
  - macOS ZIP 15,461,310 B,
    `ea2183f1b8bcafe87095c9a060631486431b55b9decba65b45904c7a3d928a18`
  - `.deb` 8,431,818 B,
    `0b6593834a6864a17a7df0d9f88015140c31fff3dec28f0154f7e045715e8ff7`
  - AppImage 11,139,576 B,
    `8c2fe5722fe2b3f41571d6181a185c3fd0fc13e3572080032091a125c854bf5a`
  - `tar.gz` 11,129,400 B,
    `578252cd676985517090465b63cdd7982b539eb7adc949a01b50a4bb0322abb2`
  - `SHA256SUMS.txt` 615 B, itself
    `57ccdc527b0ce3fdd9e18f8981a62f2bc89f7945e8d670a7051958e89bbadf46`
  - `KAELIS-LINKS.txt` 16,720 B,
    `2236ff9316e9fc635074420afe3dd273411c84eee4f6608a67fb157f93150348`
- The EXE grew 43,520 B over 0.4.13 (17,098,752 → 17,142,272) and the setup
  10,970 B (6,012,830 → 6,023,800). Recorded, not claimed as a win.
- 0.4.14 adds `kaelis-api/src/switch.rs` — `plan`, `apply`, `SwitchReport`,
  `ContentMove`, `StaleFile` and six unit tests. `reconcile_content` runs off
  the UI thread after an editor save changes `mc_version` or `loader`, replaces
  files only after their SHA-1 check, and renames unmatched files to
  `.disabled`; a vanilla target disables every mod instead of re-resolving it
  for another loader.
- The shell's shape tokens step up (11/14/17/18 px, control radius 12), panel
  fill drops 95 % → 90 % so the material reads, and `platform.rs` asks for
  `DWMWA_SYSTEMBACKDROP_TYPE` = 3 with the immersive dark mode. Both DWM calls
  stay best-effort: a rejected attribute leaves the previous frame.
- The interleaved audit is still its own dataset: 568.6 / 508.3 / 498.7 ms
  median and 692.6 / 691.9 / 686.7 ms p95 for 0.4.10 / 0.4.11 / 0.4.12.
  0.4.14 has no benchmark. See [[Kaelis Benchmark Protocol]].
- The header minimize control still hides to the tray on Windows when a tray
  exists and falls back to taskbar minimize when it does not. CI compiles the
  path; this host cannot inject native clicks, so it stays a manual check.
- reqwest builds one TLS stack: `default-features=false` with
  `json,rustls-tls,stream,http2,charset,macos-system-configuration` in the API,
  GUI and launcher crates. `native-tls`, OpenSSL and `schannel` stay out of the
  graph; `socket2` is pinned at 0.4.10 because 0.4.11 is yanked.

## Site

- https://fuvji.github.io/kaelis/ — 200, `softwareVersion` 0.4.14, footer
  `v0.4.14`.
- The committed page carries the seven 0.4.14 digests and sizes, and
  `site/downloads/SHA256SUMS.txt` is byte-identical to the release copy (both
  hash to `57ccdc52…`). `releases/latest` resolves v0.4.14.
- Pages hydrate at deploy time from `releases/latest`. A `main` push that lands
  before the release publishes can therefore show the new version beside the
  previous digests for a few minutes; the v0.4.14 release event re-hydrated the
  page. Do not treat that window as a stale committed sheet.
- Benchmark lab: 0.3.7 / 0.4.5 / 0.4.6, same `bench-lite` harness. Memory
  86.6 → 18.9 MB (−78%); startup and CLI flat/noise. The 0.4.13 interleaved
  audit is a separate dataset and is not mixed into the chart.
- Radius 6/10/14/20/28/999 px; static grain; transform-only aurora.
- Seven 1080×700 views from the 0.4.6 binary (hero Overview plus six gallery
  cards), one native dialog with arrow/Esc navigation, focus return and scroll
  lock. The hero capture has its own desktop-status rail.
- Fixed vault graph: 24 nodes, 47 edges, three labels, three highlighted
  traces, one inline SVG. No third-party request or filter.
- Smart download picker: Windows portable EXE, macOS universal DMG, Linux
  AppImage; Windows also exposes the optional setup. Direct rows cover Windows
  EXE/setup, macOS DMG/ZIP and Linux `.deb`/AppImage/`tar.gz`. No third-party
  request.
- Seven artifact slots carry size and SHA-256; the fallbacks now match the
  v0.4.14 release digests (EXE 16.3 MB, DMG 16.7 → 16.8 MB). The Windows ZIP
  stays retired from current links.
- The sticky header carries a scroll-driven progress hairline with no scroll
  listener; reduced motion and unsupported timelines hide it.
- Film poster is deferred until the film is within 300 px; the play control is a
  real MP4 link before JavaScript.
- `content-visibility: auto` remains only on below-fold sections; the graph has
  no continuous dash paint and the aurora drops `will-change`.
- Local Chromium checks at 320, 390 and 1,440 px passed before 0.4.12; the
  0.4.14 page change is the version string, seven checksum slots and seven size
  slots only.

## Environment

- This host has **no Rust toolchain**: `cargo`, `rustc`, `rustup`, `~/.cargo`
  and the MSVC Build Tools are absent, so `cargo fmt`, `clippy`, `test` and
  `build` cannot run here. GitHub CI is the compile and test gate. Formatting
  was checked with the separate toolchain under `Desktop/droplet/.toolchain`;
  clippy ran only in CI.
- `KAELIS_VAULT` is unset; the brain is synced to
  `C:\Users\fuvji\Documents\Obsidian Vault\01-Projects\Kaelis\Brain` with the
  explicit `-VaultPath` argument.

## Loaders

- Fabric and Quilt install from their meta profiles (`loader.rs`).
- Forge and NeoForge install through their own official installers
  (`forge.rs`): build resolved from Forge's promotion table or Maven metadata,
  installer SHA-1 verified against the Maven `.sha1`, then
  `java -jar <installer> --installClient <instance root>` with a minimal
  `launcher_profiles.json` when the instance has none.
- The generated `versions/<profile>/<profile>.json` supplies the main class and
  JVM and game arguments; `prepare_launch_plan` expands `${library_directory}`
  and `${classpath_separator}`, so Forge's `-p` module path resolves. The merged
  classpath keeps the profile's order (vanilla libraries, then the loader's), so
  Forge's chosen ASM stays first.
- A profile counts as installed only when `inheritsFrom` matches the instance
  version, every profile library exists, and the patched client jar is present.
  The jar location, not the profile id, decides the family: NeoForge 1.20.1
  reuses `1.20.1-forge-<build>` and the `net.neoforged:forge` coordinate.
- Since 0.4.13 setup is one ordered chain — restore game files and version
  metadata, install the JVM the metadata names, then install the loader — and
  `installing_instance`, `installing_runtime` and `installing_loader` are
  serialized UI states that keep Play disabled.
- A fast regression asserts the stage order. The ignored real-network test
  installs Java, vanilla 1.20.1 and Forge on a clean root and requires
  `health::check` to be ready. Both exist; neither was run this pass because no
  local toolchain is installed.

## Dependencies

- CI and release pin Rust **1.89.0**. `uuid` 1.29.2 requires 1.89, while
  `objc2` 0.4.1 (through `winit` 0.29) still builds on 1.89 and 1.90 but fails
  on the current stable. The workspace minimum remains 1.85.
- `kaelis-api` asks `zip` for Deflated content only; `lzma-sys`, `bzip2-sys`
  and `zstd-sys` stay out of its graph, and `ring` remains only through rustls.
- Workflows use `checkout@v6`, `upload-pages-artifact@v4`,
  `softprops/action-gh-release@v3`; artifact upload/download remain v4,
  `configure-pages` v5, `deploy-pages` v4.
- Dependabot checks Cargo and GitHub Actions weekly in
  `.github/dependabot.yml`; minor and patch Cargo updates are grouped.
- Six Dependabot PRs remain open and unmerged (#1–#6): the actions group,
  `tray-icon` 0.26, `sha1` 0.11, `rfd` 0.16, `base64` 0.23.1 (#6) and `zip`
  9.8.2 (#2). All six heads were green on 2026-11-29; #6 needed only a rebase
  and #2 carries the fallible-name migration. 0.4.14 does not include them.

## Open

- The acrylic material and the new radii are compiled and CI-green but were not
  viewed on a desktop; this host cannot present the window. Treat the DWM
  backdrop as unverified until someone looks at it on Windows 11.
- The switch plan is covered by unit tests and the CI build; it has not been run
  against live Modrinth content, so the first real version switch is still a
  check.
- Windows 10's `SetWindowRgn` rounded region is compiled and CI-green but has
  not been confirmed on a Windows 10 desktop.
- No startup, memory or idle-CPU benchmark was run for 0.4.14. The last
  `tools/bench.ps1` comparison is still 0.4.11 (67 ms CLI, 733 ms empty, 705 ms
  heavy, 90.6/91.0 MB private, 0.00% idle) and stays labelled as such.
- Review and merge the six green Dependabot PRs with the next version bump;
  moving past Rust 1.89 requires upgrading `winit`/`eframe` away from `objc2`
  0.4.1.
- A tray-restore click on the published EXE is still a manual check because
  native input injection is unavailable here.

## Links

- [[Kaelis Brain]]
- [[Kaelis Build And Release]]
- [[Kaelis Roadmap]]
