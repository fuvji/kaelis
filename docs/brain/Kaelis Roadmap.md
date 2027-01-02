---
type: reference
summary: Measured post-0.4.15 candidates, maintenance and deferred Kaelis work.
project: Kaelis
created: 2026-11-10
last_touched: 2027-01-02
title: Kaelis Roadmap
tags:
  - kaelis
  - roadmap
status: active
updated: 2027-01-02
---

# Kaelis Roadmap

## After 0.4.23

0.4.23 makes Erase cancel a live download, fixes version-change launches
(manifest classpath, stale managed Java, repair re-check), adds a complete
selection/action model to the installed content list, and tightens download,
scan-cache and erase paths. The real version-change launch test (26.4.1 →
1.21.8) now exists and passed on the local machine.

1. **Next dependency migrations, one at a time with a size and startup
   measurement:** eframe/egui 0.28 → 0.38 and reqwest 0.12 → 0.13.
2. **Manual checks still open:** tray-restore click on a published EXE,
   Windows 10 rounded region, a GUI-driven erase-during-download check.
3. **Size review:** the 0.4.21 size profile still holds; measure per-crate with
   `cargo bloat` before pinning anything.

## After 0.4.22

0.4.22 adds text-edit buttons and Ctrl/Cmd + A/C/X/V in every text field, plus
startup and update work. Sizes moved +0.05–0.19 % over 0.4.21; no new
benchmark was run.

## After 0.4.21

0.4.21 is a size release: the 0.4.20 dependency set with a size-tuned release
profile (`opt-level = "z"`, fat LTO, one codegen unit, abort, stripped). The
A/B numbers are recorded in [[Kaelis Current State]] and
[[Kaelis Benchmark Protocol]].

1. **Still open:** a same-toolchain comparison (MinGW GNU or MSVC) beyond the
   published rows, and a measured frame-pacing check of Above normal priority.
2. **Next dependency migrations, one at a time with a size and startup
   measurement:** eframe/egui 0.28 → 0.38 and reqwest 0.12 → 0.13.
3. **Size review after 0.4.21:** if resvg 0.51 or windows-sys 0.101 still looks
   too heavy next to the opt-level "z" profile, measure per-crate with
   `cargo bloat` before pinning anything back.

## After 0.4.20

0.4.20 is a dependency-maintenance release: current releases of zip,
tray-icon, rfd, resvg, qrcode, base64, the hash crates and windows-sys, current
compatible patches, CI actions on current majors, and Rust 1.100.1. No
behavior change was intended beyond the zip 9 error handling and the resvg 0.51
font resolver.

1. **Still open:** a same-toolchain comparison (MinGW GNU or MSVC) if a startup
   or size win is ever to be claimed, and a measured check of whether Above
   normal changes game frame pacing on this host.
2. **Next dependency migrations, one at a time with a size and startup
   measurement:** eframe/egui 0.28 → 0.38 (root-UI `App::ui` plus hidden-window
   `App::logic`, wgpu 30, Rust 1.95 MSRV, tray-hide and start-hidden repaint
   behavior) and reqwest 0.12 → 0.13 (rustls with an explicit provider,
   rustls-platform-verifier trust). Neither is a rubber-stamp bump.
3. **Reviewed and closed:** the six Dependabot PRs (zip, tray-icon, rfd, sha1,
   base64, actions group) are implemented on main in 0.4.20; do not merge the
   stale branches.

## After 0.4.19

0.4.19 is an identity and scheduling release: a 14-facet aurora crystal with a
glowing core replaces the six-facet mark everywhere, and launched games are
promoted to Above normal priority instead of Realtime and High. No new
benchmark was run.

1. **Done:** the seven app captures and the 26 s film were refreshed from the
   0.4.19 build with the new mark.
2. **Still open:** a same-toolchain comparison (MinGW GNU or MSVC) if a startup
   or size win is ever to be claimed, and a measured check of whether Above
   normal changes game frame pacing on this host.

## After 0.4.18

0.4.18 is a compactness and identity release: aurora crystal mark everywhere, a
960×600 default window, the sidebar brand plate and the Content refine bar
removed, one settings read per start, a 120 ms search debounce and a new
single-page site with real Minecraft screenshots and a rebuilt 26 s film.

1. **Done on 2026-12-29/30 with a portable MinGW-w64 (gcc 16.2.0) linker and
   Rust 1.100.1 GNU:** `cargo fmt --all --check`, `cargo test --workspace`
   (316 passed, 6 ignored) and `tools/bench.ps1 -Runs 5` on the local release
   build (17,379,328 B): 67 ms CLI (p95 89 ms), 169 ms empty window, 164 ms
   with 200 jars, 12.9/14.6 MB working set, 90.1/90.8 MB private, 401 handles,
   0.00% idle. Clippy 1.100.1 also passes locally (`-D warnings`). The 0.4.17
   comparison on the same GNU toolchain was not run, so no speedup is claimed.
2. **Done:** the seven site app views were re-captured at 1080×700 from the
   0.4.18 build (`KAELIS_SCREENSHOT_*`, `KAELIS_SCREENSHOT_FRAME=3000` so
   network lists settle). Tooltips are suppressed while capturing.
3. **Done:** the six generated scene images were replaced with real Minecraft
   in-game screenshots from minecraft.net (credited in the gallery), and the
   26 s film, poster and captions were rebuilt from the new captures and mark.
4. **Still open:** a same-toolchain 0.4.17 vs 0.4.18 comparison (MinGW GNU or
   MSVC) if a startup or size win is ever to be claimed.

## After 0.4.15

0.4.15 is a latency and cleanup release. The Content browser asks Modrinth and
CurseForge in separate tasks, paints the first answer and merges the second; a
provider that misses six seconds is reported while the other stays usable. A
completed instance scan is cached for the session, snapshots default to off and
the instance editor's Minecraft field is a combo box over the Mojang manifest.
The 0.4.14 acrylic request was removed: the opaque shell hid it, so it was only
compositor work. No speed claim is made until `tools/bench.ps1` reports one.

1. **Benchmark 0.4.15.** Done on 2026-12-11 with five runs: 60 ms CLI, 159 ms
   warm empty (419 ms cold), 158 ms with 200 jars, 90.5/91.1 MB private, 0.00 %
   idle. The 0.4.14 control was 62/422/539 ms and 91.1/91.8 MB. Keep the
   `tools/bench.ps1` rows separate from the older `bench-lite` and interleaved
   startup datasets, and do not claim a speedup: the cold run matches 0.4.14.
2. **Second-search check.** The streaming path now resets its received mask on
   every new search. Confirm in the running app that a second query replaces
   the first page and that a late answer from the first query cannot merge.
3. **Exercise a real switch.** Move a test instance with roughly 40 mods and a
   shader pack from 1.20.1 Fabric to 1.21.4 NeoForge, and record replaced,
   current and disabled counts, the elapsed time, and that the first launch
   reaches the title screen. The unit tests cover the planning rules, not live
   Modrinth answers.
4. **Windows 10 corner check.** The `SetWindowRgn` fallback is compiled and
   CI-green; confirm it on a real Windows 10 desktop — resize, maximize and
   restore.
5. **Loader setup evidence.** Re-run the ignored clean-root network test against
   the ordered setup chain (no Java, empty Forge 1.20.1 root) on a host with a
   toolchain, and record the elapsed time and the runtime it installed.
6. **First-frame work.** Verify the older-build sweep and the settings read stay
   off the paint path; instrument rather than guess.
7. **Next binary reduction.** `libc` is Unix-only now, so the Windows graph no
   longer links it. Find the next real reduction and record exact bytes against
   the 0.4.15 assets.

Acceptance: a change with a repeatable improvement beyond host noise, or an
honest "no change" and no version bump for performance alone.

## Maintenance

- Keep compatible dependency patches current. GitHub CI is the compile gate
  when the local host has no Rust linker; use a local MSVC or MinGW toolchain
  when one is present.
- The six Dependabot PRs (actions group, `zip`, `tray-icon`, `sha1`, `rfd`,
  `base64`) were reviewed and implemented directly on main in 0.4.20 with newer
  releases than the branches carried (zip 9.10.1, tray-icon 0.29, rfd 0.18).
  Close the stale branches; keep Dependabot's weekly pass current.
- Regenerate previews from the tagged binary, never from a stale build.
- Run an accessibility/Lighthouse review on the benchmark lab and hero.
- Add a check that every screenshot status bar matches the release version.
- Keep `site/downloads` metadata synchronized with the latest release. Pages
  hydrate from `releases/latest`, so the committed sheet has to match the tag.

## Deferred

- More chart views only if they answer a real question; no decorative dashboards.
- Custom domain and email; not needed for product correctness.
- Auto-update channel for macOS/Linux; archives are deliberate today.

## Links

- [[Kaelis Benchmark Protocol]]
- [[Kaelis Current State]]
- [[Kaelis Decisions]]
