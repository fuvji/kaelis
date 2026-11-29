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
> Latest release **v0.4.13** (2026-11-16); product page live; workspace version
> **0.4.13**. Instance setup now runs to completion — vanilla files, then the
> Java major the version metadata names, then the selected Fabric/Quilt/Forge/
> NeoForge loader — and Windows 10 draws a DPI-scaled rounded region when DWM
> rejects Windows 11's corner preference. Correctness release: no new startup,
> memory, idle-CPU or size claim.

## Repo

- Branch `main` at `e0f314e`; `origin/main` is level with it (0 ahead, 0 behind).
- Latest tag: `v0.4.13` at `e0f314e` (2026-11-16); release published
  2026-11-16 14:58 UTC.
- CI run 43876875057 green (Windows, Ubuntu, macOS, site assets); Release run
  43878890033 green; Pages deploy run 43891527260 green from the release event.
- `v0.4.8` is a historical tag only: its release run failed before publishing,
  and no published tag may be moved.
- Release: https://github.com/fuvji/kaelis/releases/tag/v0.4.13
- Nine published assets, sizes and SHA-256 from the release API:
  - `Kaelis.exe` 17,098,752 B,
    `ce66c4ee2cc12739490e8457fc4cc0fa1aab56ea53002d41946a06ec4d88ff0d`
  - `Kaelis-Setup.exe` 6,012,830 B,
    `85af476c7a3e622c51ec3d1d4e855cc2cd324531a739926f4c94cb94af229ead`
  - macOS DMG 17,531,686 B,
    `f4cf8c08ab77eeb47cc3e5a06648e1f5c255ddb5bd9f48b1753594d803e856e7`
  - macOS ZIP 15,418,277 B,
    `b122c641eac4a8e39574ab0e18b77330dde52a93c4b88028e8e2292ed283f1f4`
  - `.deb` 8,416,946 B,
    `261c806ac0edbe8441917741538b5fa3b288e55894d207bb3ace0649bf14b7a1`
  - AppImage 11,102,712 B,
    `77aaf065f1839456f7ca8e08699df0228fd10004731e5087c63598d3aa2e9aef`
  - `tar.gz` 11,105,278 B,
    `3933a7792fea512b4d1e372161c773bb942806bb95166b6ce41c0f292fcdd9ce`
  - `SHA256SUMS.txt` 615 B, itself
    `f123b6ca832a636572312dd212286373f6068ec09135b476f4f29977818891ab`
  - `KAELIS-LINKS.txt` 16,720 B,
    `35bedb96d0b1adc3bad55c6c8808825bd15780f0d597ccfa303f326981f9ad26`
- The EXE grew 10,752 B over 0.4.12 (17,088,000 → 17,098,752) and the setup
  11,154 B (6,001,676 → 6,012,830). This is a correctness release; the growth is
  recorded, not claimed as a win.
- 0.4.13 adds three behaviours: the ordered setup chain (vanilla → JVM →
  loader), `javaVersion.majorVersion` JVM selection for older versions and
  `1.8.0_x`/`8uNNN` folder names, and the Windows 10 `SetWindowRgn` fallback
  that is refreshed on resize and removed while maximized.
- The interleaved audit in the release notes is its own dataset (nine rotated
  runs): 568.6 / 508.3 / 498.7 ms median and 692.6 / 691.9 / 686.7 ms p95 for
  0.4.10 / 0.4.11 / 0.4.12. It disproved the earlier 733 ms regression reading
  rather than producing a speedup. See [[Kaelis Benchmark Protocol]].
- The header minimize control still hides to the tray on Windows when a tray
  exists and falls back to taskbar minimize when it does not. CI compiles the
  path; this host cannot inject native clicks, so it stays a manual check.
- reqwest builds one TLS stack: `default-features=false` with
  `json,rustls-tls,stream,http2,charset,macos-system-configuration` in the API,
  GUI and launcher crates. `native-tls`, OpenSSL and `schannel` stay out of the
  graph; `socket2` is pinned at 0.4.10 because 0.4.11 is yanked.

## Site

- https://fuvji.github.io/kaelis/ — 200, `softwareVersion` 0.4.13, footer
  `v0.4.13`, Last-Modified 2026-11-16 14:59 UTC.
- Live `downloads/SHA256SUMS.txt` is byte-identical to the release copy (both
  hash to `f123b6ca…`), and all seven live hash slots carry the 0.4.13 digests.
  `releases/latest` resolves v0.4.13.
- **Corrected 2026-11-29:** the committed copies were still a release behind —
  the seven `data-release="*-hash"` slots in `site/index.html` and
  `site/downloads/SHA256SUMS.txt` held 0.4.12 digests while the page footer and
  the deployed page said 0.4.13. Pages hydrates at deploy time, so only the repo
  preview was wrong. Both now carry the 0.4.13 values and match the live page.
- That push's Pages run failed on artifact lookup, not content: "No artifacts
  named github-pages were found", and the re-run reported "Multiple artifacts …
  count is 2" because attempt 1 kept its upload. A fresh `workflow_dispatch` run
  46261079672 deployed the same commit green in 34 s; re-running a Pages job
  that already uploaded is the trap to avoid.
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
  v0.4.13 release digests (EXE 16.3 MB, DMG 16.7 MB). The Windows ZIP stays
  retired from current links.
- The sticky header carries a scroll-driven progress hairline with no scroll
  listener; reduced motion and unsupported timelines hide it.
- Film poster is deferred until the film is within 300 px; the play control is a
  real MP4 link before JavaScript.
- `content-visibility: auto` remains only on below-fold sections; the graph has
  no continuous dash paint and the aurora drops `will-change`.
- Local Chromium checks at 320, 390 and 1,440 px passed before 0.4.12; the
  0.4.13 page change is the version string and seven checksum slots only.

## Environment

- This host has **no Rust toolchain**: `cargo`, `rustc`, `rustup`, `~/.cargo`
  and the MSVC Build Tools are absent, so `cargo fmt`, `clippy`, `test` and
  `build` cannot run here. GitHub CI is the compile and test gate.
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
- Six Dependabot PRs are open (#1–#6), all major-version jumps except the
  grouped actions bump. All six heads are green, read 2026-11-29:
  - #1 actions group — green in all four jobs;
  - #3 `tray-icon` 0.19 → 0.26, #4 `sha1` 0.10 → 0.11 and #5 `rfd` 0.15 → 0.16 —
    green;
  - #6 `base64` 0.22.1 → 0.23.1 — green in all four jobs (run 46258757288, head
    `9f54dce`). The Windows-only failure was a stale base, not `base64`: the
    branch had been cut before 0.4.13, and rebasing it onto `main` cleared CI
    with no code change;
  - #2 `zip` 2.6.1 → 9.8.2 — green in all four jobs (run 46260128344, head
    `19263b6`). `zip = "9"` resolves 9.8.2 once Dependabot rebased the branch.
    zip 9 returns `ZipResult<Cow<'_, str>>` from `ZipFile::name()` and
    `ZipArchive::file_names()`, so `foreign.rs`, `launch.rs`, `modmeta.rs`,
    `mrpack.rs` and `portable.rs` now propagate the error with `?`, skip the
    entry with `ok()`/`let Ok(..) else { continue }`, and keep one owned name
    for the checks that follow. The write side is unchanged: `SimpleFileOptions`,
    `start_file` and `finish` keep their signatures.
- zip 9.8.2 drops `arbitrary`/`derive_arbitrary` from the lock and adds `nix`,
  `typed-path` and `constant_time_eq`. No asset size was measured for the bump,
  so it is recorded, not claimed as a win.

## Open

- Re-run the full local gate (`fmt`, `clippy`, `test`, release build) on any
  machine with the toolchain; this host cannot, and CI is the current evidence.
- Windows 10's `SetWindowRgn` rounded region is compiled and CI-green but has
  not been confirmed on a Windows 10 desktop. The Windows 11 path was confirmed
  for 0.4.12.
- No startup, memory or idle-CPU benchmark was run for 0.4.13. The last
  `tools/bench.ps1` comparison is still 0.4.11 (67 ms CLI, 733 ms empty, 705 ms
  heavy, 90.6/91.0 MB private, 0.00% idle) and stays labelled as such.
- Keep the brain synced after each release; the 2026-11-29 pass brought the
  vault from a 0.4.10-era copy (last touched 2026-11-11) to 0.4.13.
- Review Dependabot major updates instead of merging them by default. Moving
  past Rust 1.89 requires upgrading `winit`/`eframe` away from `objc2` 0.4.1.
- Merge the six green Dependabot PRs when the version bump is decided; #2 and #6
  no longer need code work.
- A tray-restore click on the published EXE is still a manual check because
  native input injection is unavailable here.

## Links

- [[Kaelis Brain]]
- [[Kaelis Build And Release]]
- [[Kaelis Roadmap]]
