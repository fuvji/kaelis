---
type: reference
summary: Durable Kaelis choices about versioning, performance claims, distribution and web.
project: Kaelis
created: 2026-11-10
last_touched: 2026-12-30
title: Kaelis Decisions
tags:
  - kaelis
  - decisions
status: active
updated: 2026-12-30
---

# Kaelis Decisions

## Version line

- 0.4.6 resumed the requested **0.4.x** numbering; 0.4.23 is the current release.
- 0.4.23: Erase cancels a live download cooperatively (no abort-only path) and
  waits for the worker handle before deleting; launch classpath comes from the
  version manifest in order, never a whole-`libraries/` walk; content selection
  stays per instance + channel and never overwrites on paste.
- 0.5.0 and 0.6.0 tags/releases remain published as history; do not delete them.
- A version bump needs launcher code. A web-only or brain-only pass does not
  invent one.
- 0.4.10 removed UI chrome and dead source captures, but the Windows EXE grew
  one 4 KiB page. Treat that as a cleanup release, not a size or speed win.
- 0.4.11 is a real size win: the Windows EXE is 17,088,000 B, 66,048 B below
  0.4.10. It is **not** a speed win; startup and memory showed no repeatable
  improvement, and the measured startup was slower in the published run.
- 0.4.12 is visual-only: restore `DWMWCP_ROUND` while keeping the invisible
  border and borderless edge. Do not describe it as a performance or size win;
  the EXE is unchanged at 17,088,000 B.
- 0.4.13 fixes the instance setup chain and adds the Windows 10 rounded-region
  fallback. It is a correctness release; the interleaved benchmark disproved
  the claimed 0.4.11/0.4.12 slowdown rather than inventing a speedup.
- 0.4.14 is a feature release: an instance can move to another Minecraft version
  or loader in place, and its content follows. It also added the DWM acrylic
  request and one notch of radius. The request sat behind an opaque surface, so
  it could not show; 0.4.15 removed it instead of keeping a dead visual path.
  The Windows EXE grew 43,520 B; record the growth, do not call it a size win.
- 0.4.15 is a latency and cleanup release: provider answers stream into the
  Content tab, the failure bound is six seconds, and a completed scan is cached
  per instance. Snapshots default to off and the editor version is a combo box.
  Do not describe these as benchmark wins until `tools/bench.ps1` says so.

- 0.4.18 is a compactness and identity release: the aurora crystal mark, a
  960×600 default window (minimum 720×300), no brand plate above the menu bar,
  no "Filter these results" bar (Sort moved into Options), one settings read per
  start, a 120 ms search debounce and a new single-page site with real
  Minecraft in-game screenshots from minecraft.net, a rebuilt 26 s film and a
  fuvji · epufk developer card. No new speed or size claim: the local MinGW GNU
  bench is a separate toolchain row from the 0.4.15 MSVC bench.
- 0.4.19 upgrades the mark to a 14-facet aurora crystal with a glowing core
  (same 128-unit grid in `mark.rs`, `make-brand-assets.ps1` and the SVG) and
  promotes launched games to Above normal priority instead of Realtime and
  High. Above normal keeps the game ahead of other apps without starving the
  shell, audio or input; no speed win is claimed because nothing was
  benchmarked. The earlier Realtime/High entries are history.
- 0.4.20 is a dependency-maintenance release: zip 9, tray-icon 0.29, rfd 0.18,
  resvg 0.51, qrcode 0.15, base64 0.23, sha1/sha2/md-5 0.11, windows-sys 0.101,
  current compatible patches and CI actions v7/v8, on Rust 1.100.1 (current
  tray-icon and rfd require 1.92 or newer). The lockfile falls from 634 to 625
  packages and the Linux tray no longer needs libxdo. eframe/egui stay on 0.28:
  0.38 moves the App trait to a root-UI `ui` plus a hidden-window `logic` split,
  which changes the tray-hide and start-hidden paths, and brings wgpu 30.
  reqwest stays on 0.12: 0.13 changes TLS trust verification to
  rustls-platform-verifier and needs an explicit crypto provider. Both stay
  open as separate measured migrations.
- 0.4.21 keeps the 0.4.20 libraries and makes the release profile size-first:
  `opt-level = "z"` with the existing fat LTO, one codegen unit,
  abort-on-panic and stripped symbols. `[profile.release.package.windows-sys]`
  keeps `opt-level = 1` and 16 codegen units because the size-tuned single
  unit stalled rustc 1.100.1 on Windows compiling those giant generated
  bindings. Windows-sys is nearly all FFI declarations, and fat LTO still
  optimizes the final link, so the override costs no size or speed.
- The developer is **fuvji** on GitHub and **epufk** in the modding scene; the
  site names both on the developer card and in the JSON-LD `Person` node.

## Performance claims

- Same host, fixture, harness and median-of-three or no comparison.
- `tools/bench.ps1` release rows and older `bench-lite.ps1` rows are separate
  datasets; do not put them in one chart.
- Startup variation on this host is large. Interleave builds in one session
  before calling a regression; one 1,299 ms sample did not prove one.
- The 0.4.13 nine-run interleaved comparison measured medians of 568.6 ms
  (0.4.10), 508.3 ms (0.4.11) and 498.7 ms (0.4.12), with p95 of 692.6, 691.9
  and 686.7 ms. The newer builds are not slower; the old 733 ms figure was
  noise. Keep this dataset separate from the 0.3.7/0.4.5/0.4.6 bench-lite
  table.
- Never zero retry, timeout, process-wait or safety timers to claim zero
  latency. Measure real work instead.
- Memory is the measured win; start-up and CLI are flat within noise.
- No overclocking, no impossible latency claim, no synthetic competitor.

## Distribution

- GitHub Releases host binaries.
- Pages serves page, previews, checksum and links text only; binaries are deleted
  from the artifact before upload.
- Release metadata (`KAELIS-LINKS.txt`, `SHA256SUMS.txt`) is copied into
  `site/downloads` so repo and live copies agree.

## Instances and Java

- Instance setup runs one ordered chain: vanilla files, then the Java major the
  installed version metadata names, then the selected loader. Do not defer Java
  or Forge/NeoForge to the first Play.
- Resolve managed and system JVMs by `javaVersion.majorVersion`; newest alone
  is wrong for older Minecraft. 1.19 needs Java 17 even with Java 21 present,
  and `1.8.0_x` / `8uNNN` folder names mean Java 8.
- `installing_instance`, `installing_runtime` and `installing_loader` are
  serialized UI states. Play is refused while any of them is active so two
  loaders cannot install into the same root.
- Reuse a matching managed runtime whose executable already exists; do not
  redownload it on every Install Java press.
- A version or loader edit is a content migration, not a string change. Hash
  every mod, resource pack and shader pack with the same SHA-1 the provider
  indexes, ask Modrinth's bulk `version_files/update` endpoint for the newest
  build matching the target, and replace the file only after the download passes
  its own hash check. Send `version_types: ["release"]`; never let the bulk
  endpoint choose a beta or alpha build.
- Validate the provider file name before adding the local `.disabled` suffix.
  Checking the suffixed name rejects every replacement of an already disabled
  file and fails the whole batch.
- A content switch is single-flight. `switching_instance` blocks Play, Edit and
  a second switch until the completion event arrives. A running game blocks the
  switch before any file is written.
- Never delete user content during a switch. A file with no target build is
  renamed to `.disabled`, which Minecraft ignores, and the status line counts it.
- A vanilla target disables every mod rather than re-resolving jars to some
  other loader's build, because a vanilla profile cannot load them at all.
- The default build channel is `release`; the bulk endpoint must not silently
  install a beta or alpha build into an instance that asked for stable. The
  `version_types` filter is part of the request body, not a client-side
  afterthought.

## Window and TLS

- On Windows, the header minimize control hides to the tray when a tray icon is
  available. If tray installation failed, it uses ordinary taskbar minimize so
  the window cannot become unrecoverable.
- Non-Windows keeps native minimize; hiding a viewport there can block the
  restore event.
- Build one TLS stack, rustls. Do not re-enable reqwest defaults or native-tls;
  keep HTTP/2, charset handling and macOS system-proxy support.
- The shell is opaque and paints every pixel. It asks DWM only for the
  immersive dark mode, then keeps the frame borderless. No system backdrop is
  requested: the opaque surface hid it, so the request was pure compositor work.
- Panel fill stays at alpha 230 on purpose; the alpha blends against the painted
  backdrop and gives the cards their tone. It does not reveal the desktop.
- Do not add a transparent window for a material. A full-surface alpha blend is
  the opposite of the fast path.

## Packaging

- Windows ships a portable EXE and an optional per-user NSIS setup; no ZIP.
  The setup installs under `%LOCALAPPDATA%\Programs\Kaelis` with a Start menu
  shortcut and uninstaller, and carries the same binary as the portable EXE.
- All packagers read root `Cargo.toml`; crate manifests use
  `version.workspace = true`.
- One version feeds About, tray, update checks and package metadata.
- CI and release pin Rust **1.100.1**, the same compiler local builds use.
  0.4.20 moved the pin from 1.89.0 because tray-icon 0.29 and rfd 0.18 require
  Rust 1.92 or newer. The GUI still reaches `objc2` 0.4.1 through `winit` 0.29;
  the macOS CI job is the compile gate for that stack on 1.100.1.

## Web

- No ad network; GitHub Sponsors only, labelled.
- Single inline document; no font/framework/CDN dependency.
- Rounded web geometry, real Minecraft screenshot hero (minecraft.net,
  credited to Mojang Studios), reduced motion, no fixed background layer or
  third-party request. No unmeasured "fastest" or "lightest" claim.
  The native Windows border and visible frame are removed. Windows 11 keeps
  the DWM rounded-corner preference; Windows 10 falls back to a DPI-scaled
  `SetWindowRgn` region, refreshed on resize and removed while maximized.
- Sections paint without a reveal observer; the film poster is lazy.
- Charts are honest: zero baseline, direct values, data table, flat labelled flat.

## Brain

- `docs/brain` is the source of truth for humans and agents.
- Obsidian is a synced view, not a second divergent copy.
- Update the brain in the same commit as the change it describes.

## Links

- [[Kaelis Brain]]
- [[Kaelis Current State]]
- [[Kaelis Roadmap]]
