# Changelog

Every released change, newest first. The product page keeps only the latest.

## 0.4.23

- **Erase cancels a live download.** Erase on a downloading instance cancels
  the worker's `CancelFlag`, waits for the worker handle off the UI thread,
  then removes the tree with a short retry for lingering Windows handles and
  deletes the metadata record. Vanilla, runtime, Fabric/Quilt/Forge loaders,
  Forge's installer process (`kill_on_drop`), launch repair, content installs
  and version-change content switches all take the same cancel path; download
  batches use `try_collect`, so no remaining future keeps running. Staging
  `.part` files are deleted by their guard when the future drops. A late event
  from a cancelled attempt is dropped by its attempt generation.
- **Version changes launch normally.** `launch::prepare_launch_plan` replaces
  the whole-tree `collect_jars` walk with manifest-ordered
  `collect_version_jars` plus loader `library_paths` and the client jar (skipped
  only for the Forge bootstraplauncher), keeping first-wins dedupe.
  `runtime::resolve_java` ignores a configured path inside `<root>/runtime`
  when its major disagrees with the new version's `javaVersion` and drops the
  last-resort managed fallback when a major is required. Saving an edit that
  changes the version clears a managed `java_path`
  (`clear_stale_managed_java`); `InstanceRepaired` reloads the saved record.
  `health::repair_cancellable` re-checks after game files download, so a newly
  revealed `javaVersion` adds the Java (and loader) stages instead of
  continuing into a missing runtime.
- **Content manager selection.** Installed lists (mods, resource packs, shader
  packs) have a real selection model: `content_selection`, anchor, owner
  (instance + channel) and a cut/copy `content_clipboard`. Rows paint an accent
  wash (alpha 36) with a 2.5 px accent rail; plain click selects one,
  Ctrl/Cmd+click toggles, Shift+click selects the visible range, Select all
  marks the visible list, Esc/Clear empties it. A compact strip shows
  "N selected" with Enable, Disable, Copy, Cut, Erase and Paste; paste never
  overwrites (`unique_destination`: "stem (2).ext"), cut moves with a
  rename or copy+delete fallback, copy duplicates. Selection is pruned against
  each fresh scan, follows renamed files on enable/disable, drops deleted paths
  from the selection and clipboard, and becomes the pasted rows after paste.
- **Deep-scan fixes.** `download_all_with_progress_cancellable` stops on the
  first error or cancel; the installed scan cache holds at most 8 entries
  (evicts a non-selected one) instead of 12 with clear-all;
  `Instance::erase_in` retries `remove_dir_all` up to 24 times (20–160 ms
  backoff on failure only).
- **Tests added.** downloader: live local slow-HTTP transfer cancelled mid-body
  (Cancelled error, temp file gone, no finished file); runtime: a managed
  runtime for another Java major is not reused; vanilla (ignored): real Mojang
  download cancelled mid-batch, no `.part`/`.tmp` files, no version metadata;
  launch (ignored): real instance moved from 26.4.1 to 1.21.8 through repair
  and launched; gui: selection click/Ctrl/Shift/Select all/prune, paste naming,
  move, and managed Java clearing on version change.
- **Numbers (0.4.23 vs 0.4.22, CI Windows exe, 5 runs).** EXE 11,447,808 B
  vs 11,389,952 B (+0.51 %); setup 4,596,004 B vs 4,578,677 B (+0.38 %).
  Private memory 90.4 vs 95.1 MB empty and 91.1 vs 95.4 MB with 200 mods
  (−4.5 %); handles 406 vs 425; GUI window 168 vs 221 ms (200 mods 167 vs
  173 ms); CLI 72 vs 70 ms; idle CPU 0.00 %. The 58 KB EXE growth is the new
  cancel and selection code.

## 0.4.22

- **Text editing buttons and shortcuts.** Every text field and text area now
  has a compact row of thin, rounded buttons under it: **Select all**, **Copy**,
  **Cut**, and **Paste** (9.5 pt, no bold, quiet until hovered). They cover the
  Content search box, the installed filter, the instance filter, the Import
  link and file fields, every instance editor field (name, group, version,
  notes, artwork path, Java, quick join, JVM and game arguments, environment,
  pre-launch, post-exit), the new-instance name, the offline username, the
  automation draft fields, and the Settings JVM arguments. Ctrl/Cmd + A/C/X/V
  work in the same fields through egui's own clipboard events.
- **Buttons behave like the keyboard.** Select all always selects the whole
  field, even when nothing is selected. Copy copies the selection, or the whole
  field when nothing is selected. Cut and Paste replace the selection at the
  cursor and travel through the field's own edit path, so Paste keeps the
  cursor, the selection, and undo/redo. Each button posts the same egui event
  as its shortcut to the field it sits under, so a hovered row or button never
  swallows the keys; the focused field keeps them.
- **Clipboard files in text fields.** A file copied in Explorer (a file list,
  not text) pastes its full path into the path fields (Import file, Java,
  artwork) and its file name into search fields, as a real paste event with
  undo. The artwork row's picture button is now **Paste image**. The search
  pill keeps its magnifier and clear **×**; its Paste button moved into the
  toolbar directly under the pill.
- **Ctrl/Cmd + V always edits the focused field.** A focused text field now
  owns the shortcut even when the clipboard holds a picture; a copied picture
  still becomes artwork when no text field has focus, or in the artwork path
  field itself.
- **First frame (deep scan).** Instances, their cards, the accounts and the
  automation rules are read on a preload thread while the graphics context is
  created, and the saved or automatic UI scale is settled before the first
  frame instead of repainting it. On Windows the tray icon and its menu are
  built on their own message-pumping thread, so the window no longer waits for
  the shell round trip; a failure still reports the tray as unavailable.
- **DWM frame work off the UI thread.** Rounded corners, the frame-less edge
  and the dark frame are requested on a worker during the first paint (bounded
  retry, existing per-frame fallback), and fullscreen optimizations are
  disabled for the executable once through `AppCompatFlags\Layers` instead of
  costing a compositor round trip before the first pixel.
- **Quieter updates.** On Windows a newer release is verified and swapped into
  place for the next start (`stage_next_launch`) while the current build keeps
  running from the renamed backup; the next start cleans the backup. No
  restart and no console.
- **Lighter icon rasteriser.** The 64 px window icon is filled from a 4× sample
  grid with scanline spans instead of a polygon test per sample; the 14 facets
  are unchanged and the mark drift check passes.
- **Manifest, bench script, features.** `kaelis.exe.manifest` declares
  PerMonitorV2 DPI, long-path awareness and Windows 10/11 support, embedded
  through `kaelis.rc`; `tools/bench.ps1` treats a window that closes during a
  UI Automation walk as a miss instead of failing the run; `kaelis-gui` enables
  the `Win32_System_Console` feature its foreground-window guard calls.
- **Tests:** 320 passing (was 316), including the edit-button event mapping,
  the text-field id registry and the staged quiet-update swap.

## 0.4.21

- **Much smaller binaries.** `[profile.release]` uses `opt-level = "z"` with
  fat LTO, one codegen unit, `panic = "abort"` and `strip = "symbols"`. The
  generated `windows-sys` crates keep `opt-level = 1` and 16 codegen units
  through `[profile.release.package.windows-sys]`; the size-tuned single unit
  stalled rustc 1.100.1 on the local Windows host. No code, UI or behavior
  change. Published
  sizes (0.4.20 → 0.4.21): EXE 17,692,672 → **11,369,472 B** (−6,323,200 B,
  −35.7 %; −5,824,512 B and −33.9 % vs 0.4.19's 17,193,984 B), setup 6,276,629
  → 4,570,045 B, DMG 18,399,332 → 12,747,134 B, macOS ZIP 16,374,899 →
  11,080,237 B, deb 8,121,624 → 5,969,424 B, AppImage 10,738,168 → 7,756,280
  B, tar.gz 10,649,724 → 7,325,883 B.
- **Build note.** CI run `53019998497` built and tested all three platforms
  with the new profile. The local MinGW build stalled on the generated
  `windows-sys` crates before the per-package override existed.
- **Bench, published EXEs, five runs, same host (`tools/bench.ps1`).** CLI
  median 0.4.19 59.9 ms, 0.4.20 62.0 ms, 0.4.21 62.1 ms (three runs 62.1 / 62.9
  / 62.2). 200-jar window 138.7 / 145.7 / 150.0 ms (0.4.21 runs 150.0 / 154.0 /
  472.6); empty window 141.5 / 144.5 / noisy (0.4.21 medians 220.5 / 329.2 /
  300.4, clean samples 141.5–157.6). Private memory 90.2/90.8, 90.6/90.7,
  90.4/91.0 MB; idle 0.00 % on all. CLI, memory and idle are flat within noise;
  0.4.21 window timings were polluted by another build on the host, so no
  startup claim is made. Full rows: `docs/brain/Kaelis Benchmark Protocol.md`.

## 0.4.20

- **Dependencies on current releases.** `zip` 9.10.1, `tray-icon` 0.29,
  `rfd` 0.18, `resvg` 0.51, `qrcode` 0.15, `base64` 0.23, `sha1` 0.11,
  `sha2` 0.11, `md-5` 0.11 and `windows-sys` 0.101 replace the 0.4.x-era
  versions. `cargo update` also moved `tokio` to 1.55.1, `rustls` to 0.23.49,
  `webbrowser` to 1.2.9 and other compatible crates to their newest releases;
  `Cargo.lock` drops from 634 to 625 packages. `eframe`/`egui`
  stay on 0.28 and `reqwest` on 0.12: the newer egui changes the root-UI and
  hidden-window contract, and reqwest 0.13 changes TLS verification, so both
  are tracked separately in the roadmap.
- **Archive names are fallible.** zip 9 returns `ZipFile::name()` as a result.
  Foreign instance import, `.mrpack` install, portable import, mod metadata and
  native extraction now propagate or skip a non-UTF-8 entry name instead of
  assuming a string.
- **SVG text resolver.** resvg 0.51 parses with `FontdbResolver` over the same
  lazily loaded system font database, so text in imported icon SVGs renders as
  before.
- **Rust 1.100.1.** CI and release move from the pinned 1.89.0 to 1.100.1,
  because tray-icon 0.29 and rfd 0.18 require Rust 1.92 or newer. CI action
  pins move to `checkout` v7, `upload-artifact` v7, `download-artifact` v8,
  `configure-pages` v6, `upload-pages-artifact` v5 and `deploy-pages` v5.
- **Linux libraries.** tray-icon 0.29 drops the obsolete X11/XDo path, so CI
  and release no longer install `libxdo-dev`.
- **Mark drift check.** `tools/check-mark.ps1` reads the 14 facets from
  `crates/kaelis-gui/src/mark.rs` (canonical), `tools/make-brand-assets.ps1`,
  `site/assets/kaelis-mark.svg` and both inline SVGs in `site/index.html`, then
  compares every point, order and fill colour. The CI "Site assets" job runs
  it, so a copy that drifts fails the push before it reaches a release.
- **Measured: flat, one size cost.** `tools/bench.ps1`, five runs, same host,
  local MinGW GNU builds: 0.4.19 → 0.4.20 CLI 62 → 62 ms (p95 85 → 101 ms, one
  cold first sample), empty window 151 → 149 ms, 200 jars 151 → 149 ms, private
  memory 89.9/90.8 → 90.1/91.0 MB, working set 15.7/13.1 → 14.6/16.8 MB, 401/
  402 handles, idle CPU 0.00 % on both. Startup, memory and idle are flat within
  noise; no speedup is claimed. The local profile binary grew 17,381,888 →
  18,464,768 B (+1,082,880 B) from the newer resvg text stack and
  windows-sys 0.101.

## 0.4.19

- **Richer aurora crystal.** `mark.rs`, `tools/make-brand-assets.ps1` and
  `site/assets/kaelis-mark.svg` now share a 14-facet crystal: ice and sky crown,
  Kaelis blue and aurora teal shoulders, a bright mint and ice core, and violet
  and indigo toward the tip, still on a transparent canvas with no plate. The
  app icon, installer, README mark, PWA icons, touch icon, social card, and
  the site header and footer inline SVGs are regenerated from the same points.
- **Above normal game priority.** `power::promote` now sets
  `ABOVE_NORMAL_PRIORITY_CLASS` in one call instead of trying
  `REALTIME_PRIORITY_CLASS` and falling back to `HIGH_PRIORITY_CLASS`. The game
  keeps the EcoQoS opt-out and the 0.5 ms scheduler tick. No speed claim: this
  was not benchmarked.
- **Fresh app captures and film.** The seven 1080×700 site captures and the
  26 s film, poster and captions were rebuilt from the 0.4.19 build with the
  new mark.

## 0.4.18

- **Aurora crystal mark.** `mark.rs` now paints a six-facet aurora crystal
  shard; `tools/make-brand-assets.ps1` regenerates the PNG icons, ICO, touch
  icon, OG card and `kaelis-mark.svg` from the same geometry.
- **Compact window.** Default inner size 960×600, minimum 720×300, sidebar
  164 pt (50 pt rail), slimmer sidebar margins. The window size and the app
  now share one `load_settings()` read per start.
- **Sidebar brand plate removed.** The logo and KAELIS text above the menu bar
  are gone; the Overview and About cards keep the mark.
- **Content cleanup.** The "Filter these results" bar and the `mod_refine`
  buffer are removed; Sort moved into the Options row. Labels, hints, empty
  states, account rows and the release summary are shorter. Mod search
  debounce is 120 ms (was 200 ms).
- **New product page.** Horizon-inspired single page with real in-game
  Minecraft screenshots from minecraft.net, app gallery, developer card
  (fuvji · epufk), benchmark lab and checksums. `manifest.webmanifest`,
  `llms.txt` and `sitemap.xml` follow.
- **New app captures.** The seven site screenshots were re-taken from the
  0.4.18 build at 1080×700; tooltips are suppressed in capture mode and the
  sidebar account line now fits the narrower rail.
- **New film.** The 26 s site film was rebuilt from the new captures and the
  aurora mark, with the same ambient score and captions.
- **Local bench.** `tools/bench.ps1`, 5 runs, MinGW GNU build (Rust 1.100):
  67 ms CLI (p95 89 ms), 169 ms empty window, 164 ms with 200 jars,
  12.9/14.6 MB working set, 90.1/90.8 MB private, 401 handles, 0.00% idle.
  Separate toolchain from the 0.4.15 MSVC row; no speedup is claimed.
- **Private mirror.** Full history and tags are mirrored to the private
  repository `fuvji/kaelis-backup`.

## 0.4.17

- **A new file is never deleted by cleanup.** If a replacement carries the name
  of a different old file in the same batch (`a.jar` becomes `b.jar` while old
  `b.jar` becomes `c.jar`), the committed `b.jar` now stays. Cleanup removes
  only names that no committed file uses. A stale file that shares a committed
  name is left alone instead of being disabled.
- **A failed final rename rolls the batch back.** When a commit fails, files
  already replaced are restored from the backups that are kept until the whole
  batch commits. The temporary downloads that were not renamed yet are removed.
- **Version filters are checked first.** Any of `--show-snapshots`,
  `--hide-snapshots`, `--show-alpha` and `--show-beta` now fails unless
  `--list-versions` is present. Before, a report command could silently ignore
  the filter.
- **The failure path is tested.** A two-file switch batch forces one download to
  fail and asserts that both old files stay and no temporary file remains. A
  second test covers the old-name collision.

## 0.4.16

- **Snapshots are hidden in the CLI by default.** `--list-versions` lists stable
  releases unless `--show-snapshots` is passed, which matches the GUI default.
  `--hide-snapshots` stays accepted for existing scripts.
- **The switch changes its files as one batch.** Every replacement downloads and
  hash-checks under a temporary name. Final names change only after the whole
  batch passes, so one failed download cannot mix a new mod set with the old one.
  An old `.disabled` file is removed when its replacement is committed.
- **No unmeasured superlative.** The page and README now say "a fast, light
  native launcher" instead of "fastest, lightest"; no competitor run exists.
- **Modrinth bulk updates, CurseForge fallback.** The bulk switch uses Modrinth's
  hash index. A CurseForge-only file with no Modrinth match is disabled instead
  of being loaded against the target version.

## 0.4.15

- **Content paints from the first answer.** Modrinth and CurseForge are asked in
  parallel, but each page now reaches the Content tab as soon as its provider
  replies. The slower catalogue no longer holds the faster one behind a blank
  pane; it merges when it arrives. A provider that misses a six-second budget
  is reported as unavailable while the other stays usable.
- **Return visits are instant.** A completed instance scan is kept in memory.
  Selecting that instance again shows its content counts and installed list at
  once while a fresh scan runs on the worker; the pane never blanks first.
- **Snapshots are off by default.** New and existing settings that never chose a
  version filter open on stable releases. The snapshot, alpha and beta switches
  remain available.
- **The instance version is a dropdown.** The editor lists the Mojang manifest
  instead of asking for a typed id. Saving a new version still re-resolves every
  mod, resource pack and shader pack, and Play repairs the missing game files,
  Java runtime and loader.
- **The switch is stable-only and single-flight.** The bulk update asks Modrinth
  for `release` versions, so a beta or alpha build cannot slip in. A previously
  disabled replacement keeps its `.disabled` suffix, files beyond the 400-file
  cap are reported instead of counted as compatible, and Play or Edit waits for
  the switch to end. A second switch cannot start while one runs.
- **Removed the no-op acrylic request.** 0.4.14 asked DWM for a blurred
  backdrop behind an opaque surface, so it could not show and only added a
  compositor request. The solid path, rounded corners, dark theme and palette
  remain. No visual feature is lost.
- **Build graph cleanup.** `libc` is now a Unix-only dependency, so Windows no
  longer links it; the Unix advisory-lock code still uses it. Crate manifests
  inherit `rust-version` and `license-file`, and the redundant `homepage` fields
  are gone.

## 0.4.14

- **Changing the Minecraft version carries the content with it.** Saving a new
  version or loader on an instance re-resolves every mod, resource pack and
  shader pack against Modrinth for that target in one pass. A file with a
  compatible build is replaced after its SHA-1 check; a file with no build is
  disabled instead of crashing the first launch. The status line reports how
  many moved, how many already matched, and how many were disabled.
- **Acrylic window material.** The frameless shell asked DWM for the acrylic
  backdrop and the dark material. The opaque surface hid it, so it never read
  as glass; 0.4.15 removes the dead request. Windows 10 rejected the attributes
  and kept the painted surface; the rounded-region fallback is unchanged.
- **Softer geometry.** Panel, card, control and menu radii move up one step
  (10/13/15/16 to 11/14/17/18, control 11 to 12) and the shell fill sits at
  90 % instead of 96 %, so the material reads through without changing a single
  palette colour.

## 0.4.13

- **Instance setup now finishes itself.** Creating an instance installs the
  version-matched Java runtime immediately after the game files, then installs
  the selected Fabric, Quilt, Forge or NeoForge loader. Play stays disabled
  until that answer arrives, so the first launch no longer starts a Java or
  Forge download and a second installer cannot race the first.
- **The version's Java major wins.** Managed and system JVMs are selected by
  the `javaVersion.majorVersion` in the installed version metadata. Minecraft
  1.19 gets Java 17 even when Java 21 is present, and host folders such as
  `jdk-1.8.0_202` and `jdk8u402` resolve to Java 8. A matching managed runtime
  is reused rather than downloaded again.
- **Windows 10 now has rounded corners.** Windows 11 keeps its DWM rounded
  clip. When DWM rejects that attribute on Windows 10, the borderless window is
  clipped to a DPI-scaled native region, updated on resize and replaced with a
  full rectangle while maximized.
- **No startup slowdown.** Nine rotated, interleaved runs measured median
  startup at 568.6 ms (0.4.10), 508.3 ms (0.4.11) and 498.7 ms (0.4.12), with
  p95 at 692.6/691.9/686.7 ms. There is no repeatable 0.4.11/0.4.12 regression;
  the earlier 733 ms figure was run-to-run variance. Retry, timeout and safety
  timers are unchanged.

## 0.4.12

- **The compositor's rounded corners return.** Windows 11 now clips the
  borderless launcher to the standard rounded-rectangle shape again. The native
  border stays invisible and the visible frame thickness stays zero, so the pale
  edge that motivated the 0.4.2 opt-out does not come back. Windows 10 ignores
  the attribute and keeps its square corners.
- **Visual-only change.** No performance or binary-size claim is made for this
  release; no startup, memory or CPU behavior changed. The Windows EXE stays at
  17,088,000 B, and all seven 0.4.12 assets passed their published checksums.

## 0.4.11

- **Minimize now hides to the tray.** The header button uses the same native
  tray-hide path as the menu; the taskbar button leaves with the window and the
  tray icon restores it. Non-Windows targets keep their native minimized state
  because hiding the viewport there can prevent the restore from being handled.
- **Removed the duplicate TLS backend.** The request clients compiled both
  rustls and native-tls because reqwest's defaults were left on. They now use
  rustls only while retaining HTTP/2, charset handling and macOS system-proxy
  support. The Windows EXE is 17,088,000 B, 66,048 B below 0.4.10; the setup is
  6,001,184 B. All seven release assets passed their published checksums.
- **Measured, no invented win.** The published 0.4.11 binary ran through the same
  `tools/bench.ps1` three-run harness: 67 ms CLI, 733 ms empty, 705 ms heavy,
  90.6/91.0 MB private and 0.00% idle. 0.4.10 measured 549/424 ms and
  90.6/91.8 MB. Startup variance is high, but 0.4.11 has no measured startup,
  memory or idle-CPU improvement to claim.
- **The 0.4.9/0.4.10 baseline is flat.** Three runs of each build showed
  startup, memory and idle CPU within run-to-run noise. The 0.4.10 UI cleanup is
  visual and source cleanup only.

## 0.4.10

- **The Instances list is quieter.** The `RUNNING` badge and the technical
  root-path row are removed. A running game still replaces Play with Quit on
  its card, so the state is shown by the action instead of repeated as a label.
- **The startup switch says what it does.** **Run Kaelis on Startup** replaces
  “Start Kaelis when I sign in”; the same per-user entry opens the launcher
  hidden in the tray.
- **Dead source weight removed.** The unreferenced root `screenshots/` and
  `media/` copies are gone; `site/` keeps the optimized images and video it
  actually serves. The per-card path string is gone with the row that used it.
  One compatible dependency patch is included. No performance number is
  claimed for this cleanup release.

## 0.4.9

- **Clean no-Java Forge instances repair in launch order.** The repair pass used
  to install a JVM first, but an empty instance has no
  `versions/<version>/<version>.json` for the runtime installer to read; the
  install failed with “The system cannot find the path specified” and Forge was
  never reached. Repair now restores the client files and metadata, installs the
  JVM the metadata names, then runs the Forge installer. This was reproduced on
  an empty 1.20.1 Forge root with no Java and confirmed fixed end to end; the
  old “needs its own installer” status is absent.
- **Regression coverage.** A fast test asserts the stage order for a clean
  no-Java Forge instance, and an ignored network test installs Java, vanilla
  1.20.1 and Forge and requires `health::check` to be ready afterwards.
- **Release runner.** macOS universal builds now run on `macos-26-intel`; the
  temporary manual fallback workflow is removed. The build is pinned to Rust
  1.89.0 because the GUI toolkit reaches `objc2` 0.4.1 through `winit` 0.29 and
  that crate no longer compiles on the current stable toolchain. No performance
  number is claimed for this correctness release.

## 0.4.7

- **Forge and NeoForge are installed by Kaelis, not by the user.** The loader
  picker set `forge` or `neoforge` but never provisioned it, so every Play
  ended in “forge loader is not installed and needs its own installer”. The
  launcher now resolves the build from Forge’s promotion table (or either
  loader’s full Maven list), downloads the official installer, verifies its
  published SHA-1, runs it headlessly with `--installClient` in the instance
  root, and reads the launcher profile it writes. NeoForge 1.20.1 is handled
  through its legacy `net.neoforged:forge` coordinate, and the patched client
  jar’s location — not the profile id it shares with Forge — decides which
  family installed it. Launch uses that profile’s main class and JVM/game
  arguments with `${library_directory}` and `${classpath_separator}` resolved,
  and keeps the profile’s classpath order; a profile missing any library or its
  patched client jar is treated as not installed and repaired before the next
  start. No performance number is claimed.
- **Unused archive backends left the build graph.** `kaelis-api` now enables
  only `zip`’s Deflated support, because every Kaelis path reads or writes
  Deflated mod jars, `.mrpack` files and portable backups. `cargo tree` no
  longer shows `lzma-sys`, `bzip2-sys` or `zstd-sys` under the crate; `ring`
  remains only through rustls. No binary-size claim is made without a build.
- **The page now reads like a vault graph.** A fixed, inline 1,600×1,000
  constellation adds 24 nodes, 47 edges, three labels and three highlighted
  traces, without a third-party request or blur filter. The graph is masked
  away from the copy side, drifts 8 px total over 72 seconds, and has a single
  staged entrance; the former dash paint loop and film pulse are gone. Preview
  cards became real image links into a native dialog with arrow/Esc navigation,
  title-first focus, focus return, pointer-safe backdrop dismissal and stable
  scrollbar geometry. The OS picker tints its recommendation, checksum rows copy
  in place, benchmark values fade, and mobile gets a native section menu.
  Metadata contrast was lifted for AA; reduced motion freezes the graph,
  entrance, preview scale and value fade. The Overview capture now sits in an
  18 px desktop frame with a local-status rail and opens as the seventh view;
  key panels gained a restrained top highlight. The download tile follows the
  selected platform and the sticky header gains a reduced-motion-safe scroll
  progress line.
- **Windows setup returns alongside the portable EXE.** The optional per-user
  NSIS installer is restored as `Kaelis-Setup.exe`: Start menu shortcut,
  uninstaller, no admin rights, and the same binary as the portable download.
  The portable ZIP remains retired; `Kaelis.exe` stays the default.
- **The compositor frame is gone.** Windows no longer asks DWM for rounded
  corners; it removes the native border, visible frame and rounded clip instead,
  and clears the first frame to the dark backdrop so no pale line flashes.
- **Upkeep moved to current supported releases.** `webbrowser` 1.2.7 is the
  only compatible crate patch left; the workflows now use `checkout@v6`,
  `upload-pages-artifact@v4` and `softprops/action-gh-release@v3`, all with the
  inputs this repository already passes. A weekly Dependabot pass keeps Cargo
  and Actions current without a manual sweep. Linux dependency installs retry
  transient apt fetches and stop after ten minutes instead of hanging.
- **The page ships less dead code.** Two superseded preview-card motion rules,
  the earlier button easing, unused share/copy-link handlers, the reveal
  observer and the `js` marker are gone. The film poster is deferred until the
  film is within 300 px; in a Chromium check at 520×944, its 147,409 B was absent
  from the initial resource list and loaded after scrolling. The play control is
  a real MP4 link without JavaScript. CI now checks the macOS ZIP link too.
- **Downloads choose the right platform.** The page detects Windows, macOS or
  Linux, recommends the native artifact and keeps every direct row. macOS ZIP
  and Linux `tar.gz` now have hydrated sizes and checksums; the no-JavaScript
  fallbacks match the v0.4.6 release instead of older local files. iPadOS and
  Linux ARM are not offered the x64-only packages.
- **A cleaner moving surface.** Preview cards get a small pointer-only
  perspective tilt, buttons and links share one easing, and the benchmark trend
  line draws once; all of it is frozen by `prefers-reduced-motion`.
- **The repository has a graph.** `docs/brain/Kaelis Repo Graph.md` maps crate,
  runtime, release and page edges from the manifests and workflows, with a copy
  in Obsidian.
- **The benchmark lab compares three releases on one harness.** 0.3.7, 0.4.5 and
  0.4.6 now share a zero-baseline chart, a memory-trend line and a data table.
  The real memory result is 86.6 MB → 18.9 MB (−78%); startup and CLI are
  labelled as flat/noise instead of being sold as wins.
- **A smoother web system.** A 6/10/14/20/28 px radius scale, pill controls, a
  static grain texture and a transform-only aurora keep the page softer without
  adding a third-party request or a paint filter. Below-fold sections use
  `content-visibility` to reduce initial rendering work.
- **Compatible dependencies refreshed.** `cargo update` moved 24 crates to their
  newest semver-compatible patches, including openssl, rustls-pki-types, toml,
  uuid and zstd. CI on three platforms is the compile gate.
- **A project brain for humans and agents.** `AGENTS.md` and `docs/brain/` hold
  architecture, release, benchmark, web, decision, roadmap and current-state
  notes, with a sync path into Obsidian.
- **Download and share links corrected.** README install links now point at
  GitHub Releases, where the binaries actually live, and the share copy uses the
  current 297 ms figure.

## 0.4.6

0.4.6 resumes the 0.4.x numbering requested for the product. The 0.5.0 and
0.6.0 sections below remain as history.

- **The page is compact and alive.** A fixed aurora drifts behind the document,
  sections use less vertical space, features and performance notes sit in two
  columns, previews use three, and the oversized share block is gone. The only
  third-party requests are still the ones a click makes.
- **Downloads are served by the release.** The page points at
  `releases/latest/download/…` and the Pages artifact carries the page, its
  previews and checksum files instead of ~100 MB of installers. Deploys are
  fast again and every binary has one canonical host.
- **Packaging reports the real version.** AppImage, DMG and bundle scripts read
  the workspace manifest, so the version no longer resolves to an empty string
  or a stale fallback.
- **Fresh measurements.** 0.4.6: 297 ms to a window, 63 ms for `--version`,
  18.9 MB idle working set and 0.00% idle CPU on the benchmark host. Window
  time is within run-to-run noise against 0.4.5; the native cache targets
  repeated game launches rather than window creation.
- **Native libraries still unpack once.** The cache keyed by the version
  document and each native jar's size and mtime stays in this line.

## 0.6.0

- **Native libraries are unpacked once per version.** The first launch of a
  version extracts LWJGL, JNA and Netty natives into a cache keyed by the
  version document plus every native jar's size and modification time. Later
  launches reuse that directory, so a repeat start no longer unzips the same
  jars. An upgraded or re-downloaded jar produces a new key, so an old cache
  can never serve a stale DLL, and a staging directory is published with one
  rename so a cancelled launch leaves nothing half-written behind.
- **The product page charts its own benchmarks.** The measured 0.3.7 → 0.4.0
  table is now an interactive chart, with the same numbers the README prints
  and no invented competitor baseline. Two more real screenshots complete the
  preview grid, and section reveals respect `prefers-reduced-motion`.
- **Sponsorship is direct and disclosed.** GitHub Sponsors is linked from the
  repository and the page, and one hand-reviewed sponsor slot replaces the ad
  network the project deliberately does not use. No new requests, scripts or
  cookies are added to the page.

## 0.5.0

- **Games run at realtime priority.** A launched JVM is promoted to
  `REALTIME_PRIORITY_CLASS` immediately after spawn and stays there for its
  whole life. The class needs `SeIncreaseBasePriorityPrivilege`, so an ordinary
  desktop refuses it and the same call settles on `HIGH_PRIORITY_CLASS`; the
  game is never left at normal priority either way.
- **No power throttling on the game.** The same promotion clears Windows'
  EcoQoS execution-speed bit on the game process, so a backgrounded or
  full-screen session keeps the performance cores instead of being parked on
  efficiency cores at a reduced clock.
- **A 0.5 ms scheduler tick while a game runs.** `NtSetTimerResolution(5000)`
  is requested at spawn and released when the process exits, with
  `timeBeginPeriod(1)` as the fallback when the export or the request is
  unavailable. The guard drops on every path, including a crash or Stop, so no
  fast timer is left behind. Windows 10 2004 and newer scope a request to the
  calling process; older builds apply it machine-wide.
- **One client JVM switch.** Parallel reference processing stays, and the
  shared `hsperfdata` mapping is turned off on every launch. GC pause targets,
  string deduplication, and `DisableExplicitGC` were considered and left out:
  none is measured on this project, and suppressing explicit GC can strand the
  direct buffers some mods allocate. Region sizes, survivor ratios, and thread
  counts stay on HotSpot's ergonomics.
- **Instant first frame.** Retiring older builds, the staged-update purge, and
  the one-time legacy keychain cleanup moved from the start-up thread to the
  worker pool, so the window is painted while that housekeeping runs.
- **A faster site.** The product page is one inline document with no fonts,
  scripts, or blur filters to fetch or compose; every image below the fold is
  lazy and the film reads no bytes until it is played.

## 0.4.5

- **The console cannot come back.** A GUI launch now detaches the console
  Windows attaches to a console-subsystem binary, even when it was started from
  a terminal. A hidden console still exists and can be restored as a black
  window in front of the launcher; a detached one cannot. `--help`, `--version`,
  and the headless commands keep their terminal output.
- **Every restore targets the launcher.** The window lookup rejects consoles,
  IME windows, and other helper windows before the title match, and prefers the
  process's real launcher window over any titled fallback.
- **The launcher always returns after a game.** The game-exit fallback restores
  a game-hidden window even when the toolkit never paints another frame, so a
  quit, a crash, or a launch error leaves the launcher on screen.
- **Deliberate hides survive a game.** Tray Hide and a sign-in start clear the
  game-hidden flag, so the exit of a running instance no longer pops a window the
  user put away.
- **No extra work at exit.** The normal quit path starts no helper process,
  script, or console; the restore is a bounded window lookup and a single show.

## 0.4.4

- **Proprietary licence.** Kaelis is now freeware: free to download and use, not
  to redistribute or modify. The MIT licence no longer applies to new builds;
  0.4.3 and earlier keep the terms they shipped with.
- **The new terms ship inside the packages.** The portable ZIP, the installer,
  the portable guide, and the published licence page all carry the Kaelis
  licence instead of the MIT text.
- **A product README.** One line per feature instead of paragraphs. The full
  history lives in this file, and build and maintenance notes moved to
  `DEVELOPING.md`.
- **Compact site copy.** Shorter feature cards, FAQ answers, and metadata; no
  open-source claims.

## 0.4.3

- **Back in the taskbar.** The forced `WS_EX_TOOLWINDOW` rewrite is gone, so a
  normal launch keeps a taskbar button and Alt+Tab entry again. The window also
  carries a real title (`Kaelis`), which was empty before, so the shell has a
  name for it instead of the raw process name. Minimize is an ordinary minimize
  on every platform; the tray icon remains, and its **Hide** is the explicit way
  to put the window away. Deleting the style hook also removes an unsafe window
  subclass and its retry path from every frame.
- **The game stays at high priority.** A launched JVM is promoted once, right
  after spawn, and is never demoted. The foreground hook, its message-loop
  thread, the idle demotion, and the EcoQoS throttle on the game are all gone,
  so alt-tabbing no longer drops the world loading in the background to idle.
  `REALTIME_PRIORITY_CLASS` is still not used: it needs elevation and can starve
  input and audio. High is the highest class that is both reachable and safe.
- **One version everywhere.** Every crate now inherits the workspace version
  instead of carrying its own. 0.4.2 shipped a launcher that reported itself as
  0.4.2 in the tray, About card, update check, and report metadata; 0.4.3's
  single value cannot drift again. The release and link scripts read that one
  value.
- **Lighter.** The shipped Windows executable is **17,232,896 B** (**16.4 MB**),
  4,608 B smaller than 0.4.2's, with the same icon and both renderers.
- **Tests:** 282, with `cargo fmt --check` and Clippy `-D warnings` clean.

## 0.4.2

- **The taskbar is really gone this time.** 0.4.1 wrote `WS_EX_TOOLWINDOW`
  once, and both winit and Explorer recompute the style when the window is
  shown, so the button came back. The window procedure now edits every
  `WM_STYLECHANGING` for `GWL_EXSTYLE`, keeping `WS_EX_TOOLWINDOW` and dropping
  `WS_EX_APPWINDOW`, so no later style write can restore the button. The
  viewport also asks the toolkit for a taskbar-less window
  (`ViewportBuilder::with_taskbar(false)`), which deletes the tab at creation
  and after an Explorer restart. Verified against the running release: the
  visible window has `WS_EX_TOOLWINDOW`, no `WS_EX_APPWINDOW`, and the shell's
  taskbar exposes no Kaelis item — before and after a hide/show cycle.
- **Everything from 0.4.1.**

## 0.4.1

- **The window bar is only a handle.** The selected channel's name is gone from
  the strip: the rail already shows it and the page below repeats it. The bar
  keeps the drag surface and the three window controls.
- **The game in front runs at high priority.** A launched JVM is promoted to
  `HIGH_PRIORITY_CLASS` while it loads and while it owns the foreground, and is
  demoted to `IDLE_PRIORITY_CLASS` only after it has been in front once and the
  user switches away. A JVM loading mods and a world is therefore never
  throttled before its window appears, and a background instance still gives up
  the fast cores through EcoQoS. A Windows test spawns a child process and
  asserts both classes. Unix does not let an unprivileged process raise another
  process's priority, so there is no equivalent switch to flip there.
- **Parallel reference processing.** The default flags add
  `-XX:+ParallelRefProcEnabled` beside the heap and G1 settings, so
  weak-reference cleanup uses every collector worker instead of one. No region
  size, pause target, or thread count is pinned.
- **The icon is back.** The executable embeds `assets/kaelis.ico` again and the
  window sets the same 64 px mark, so Explorer, dialogs, and the tray menu show
  the brand instead of a generic executable. The ICO costs 46,732 B; the
  rebuilt executable is **18,357,760 B**, the same size as 0.4.0's.
- **Scope, stated plainly:** the launcher can give a game the highest practical
  scheduling priority and tune its JVM, but it cannot overclock a CPU or GPU and
  it cannot make Minecraft's single render thread multi-core. No timer that
  protects disk, network, or correctness was removed.
- **Tests:** 283 (the window-icon test returns with the icon, and the taskbar
  style rewrite is asserted as a pure function).

## 0.4.0

- **An idle launcher is off the schedule.** A hidden or unfocused Kaelis asks
  Windows for background processing mode and EcoQoS, so its threads sit at the
  bottom of the CPU priority, its disk and memory priorities are at their
  minimums, and the scheduler is free to run it on efficiency cores at a low
  clock. With the lowest memory priority the OS also pages it out: the working
  set falls from ~81 MB to ~32 MB, and to ~19 MB after a tray wake.
- **A hidden launcher no longer burns a core.** Hiding the window left the
  toolkit waiting for a paint an invisible window can never deliver, so its
  event loop spun at 5.13 % of a core in a 60-second hidden sample. The
  window is now minimized before it is hidden — which is the state the toolkit
  checks before scheduling another paint — so a hidden launcher costs 0 ms of
  CPU in every 2-second window after start-up, with no frames and no timers.
- **Updates install instantly, without a console.** The verified download is
  renamed into place *inside* the running launcher (Windows permits renaming a
  running image), and the new build starts with the pid it must wait for. The
  batch script, its one-second poll, and the black console window a restarted
  build used to flash are all gone from the normal path; the script remains only
  as the fallback for an install that refuses the rename.
- **The instance governor is event-driven.** Background instances were demoted
  by a timer that woke every 1.5 s and could be up to 1.5 s late; a foreground
  hook now demotes the moment the user switches away and promotes the moment
  they come back, and a demoted instance also gives up the fast cores through
  EcoQoS. Between switches the governor thread blocks in the message queue and
  costs nothing.
- **`--replace-pid`** is the internal hand-off the updater uses: it waits on the
  replaced process's handle rather than polling for its pid to disappear.
- **Dependencies.** `windows-sys` was unified on 0.61 across all four crates
  (two versions were being linked before).
- **Tests:** 281 passing (was 279), including the in-place swap and the backup
  cleanup that the instant updater depends on.

### From 0.3.7

- **No keyboard shortcuts.** `Ctrl/Cmd + 1…5`, `Ctrl + F`, and `Ctrl + S` are
  gone together with `tab_from_shortcuts` and the shortcut labels in the rail
  tooltips, the Instances count line, the Settings scale row, and the item
  tooltips. Nothing is consumed before the widgets see it. Standard text
  editing is untouched: Tab still moves focus, Escape still dismisses a preview,
  and the clipboard still pastes into a field.
- **Six captions and nine decorative labels removed.** The window bar carries
  only the tab name and three controls — no `PLAYING` pill and no status
  sentence; `ACTIVE INSTANCE` and its `Manage content` button are gone from
  Overview; `Your instances` is gone from Instances, which now starts with its
  filter row; `BROWSE`, `INSTANCE`, and the `Loader` labels are gone from
  Content, along with the `MC 1.21.1` and `fabric` chips that repeated what the
  instance box already said, the `50 of 50` counter, the `Add files…` button
  beside Folders, and the `Detected fabric` pill that repeated the combo box.
- **Helper sentences deleted.** `Name it to begin.`, `Pick a Minecraft version.`,
  `Java installs on first play.`, `Name it above, pick a version, and Play
  provisions Java and the client.`, the `Mods, packs, shaders, and worlds stay
  together.` line, and the whole **Zero-setup services** card are gone. The
  Create button refuses and explains itself in its own tooltip instead.
- **Copy:** the tagline is **Minecraft Launcher** (app, README, site title, and
  hero), the sidebar credits **Rust** instead of `Rust 2024`, and both create
  surfaces say **Create instance**.

### From 0.3.6

- **The Content screen has no boxes left to read.** The All / Installed / Not
  installed filter row is gone, and with it the two pills that sat beside every
  result title: an `Install` action already means the project is absent and an
  `Erase` already means it is present, so the pills repeated the button. The
  provider is still in the Details preview, where a single project is being
  examined. The filter enum and its plumbing are deleted rather than hidden, so
  nothing dead is left behind, and each row now lays out two fewer widgets.
- **Search fields are capped, not stretched.** The mod search, the results
  refine, the installed filter, and the instance filter stop at 420/320/300/330
  points instead of filling whatever width the window has, and the sort control
  shares the refine row. On a 1440 px display that is most of a row of empty
  surface removed from three bars.
- **Every text button is tighter.** Default padding drops from 12×4 to 9×3, and
  the fixed Install width from 96 to 78 points (the longest state label plus the
  compact padding), so Create, Play, Install, Erase, Copy, and Search all lose
  the same dead margin without changing the 26 pt control height or the row
  alignment.
- **The window bar is a handle and a title.** Header padding drops from 7 to 4
  points and the tab name from 14 to 12.5; the status sentence moved to the
  footer, where it truncates instead of pushing the FPS readout and the full
  text stays one hover away.

### From 0.3.5

- **The window can be made short again.** The minimum height drops from 520 to
  320 points, and the restore check reads the same constant, so a window you
  resize small reopens small instead of snapping back to 1080×700. The floor
  is what the chrome actually needs: header, footer, margins, and the 220 pt
  body floor the Content browser sets for its panes. Everything below that
  scrolls. Read back from the running window, the drag limit is 760×320.
- **The sidebar stops overlapping itself.** The identity card is replaced by the
  30 px avatar button when the tab list leaves less than 88 pt below it, so a
  short window still shows all five tabs. Signed out, that disc reads `K`
  instead of the `N` it was taking from the words "No account".
- **Two waits removed.** A typing pause in the Content browser now starts its
  search after 200 ms instead of 450 ms, and on macOS and Linux the launcher
  notices a finished game every 100 ms instead of every 300 ms (Windows was
  already event-driven). Neither changes what is sent or how often a game is
  polled while it runs.

### From 0.3.4

- **Smoothly rounded corners, from the compositor.** The window asks Windows 11
  for rounded corners and a border-less edge, so the rounding happens at
  composition time and costs the launcher nothing per frame: no transparent
  surface, no per-pixel alpha, no extra draw. Windows 10 ignores the request and
  keeps its own default, as do macOS and Linux.
- **The window controls are drawn as strokes.** Minimize, maximize or restore,
  and close are painted lines in the system's own shapes instead of font
  glyphs, so they stay crisp at every scale factor and no longer depend on the
  icons a font happens to carry. Close keeps the system's red hover.
- **Every drop shadow is gone.** Cards, menus, and popups are separated by flat
  surfaces and hairlines only: fewer feathered shapes to tessellate, and no
  pixels lit in a dark room that an OLED panel would otherwise switch off.
- **The window surface is opaque.** The launcher paints every pixel it owns, so
  requesting per-pixel transparency bought nothing and cost a full-surface
  alpha blend on every frame. Measured on the development host, window time and
  working set move within host noise either way; what changed is that work was
  removed rather than added.

### From 0.3.3

- **Every component sits at its newest patch release.** `openssl-probe` 0.2.2,
  `roxmltree` 0.21.2, and `rustix` 1.1.6 replace their previous patch versions.
  No behaviour changes were needed; the launcher is built, linted, and tested
  against the newest versions crates.io offers inside the ranges the project
  already allows.

### From 0.3.2

- **The launcher remembers how it was left.** The window reopens at the size it
  was last settled on, and the switches reopen where they were set: version-list
  snapshots, alpha and beta versions, required dependencies, the search
  providers, and search-as-you-type. A maximized window is never recorded, so
  restoring never pins the launcher to a full screen, and a corrupt or
  implausible saved size falls back to the default that fits a 1366×768 laptop.
- **The window is a frameless overlay.** There is no native title bar: the
  launcher's own header is the handle. Drag anywhere on the strip to move the
  window, double-click it to maximize or restore, and use one control each to
  minimize, maximize or restore, and close. Close ends the process immediately,
  with the current geometry written first. On Windows minimize still hides to
  the tray. Resizing works from all eight edges and corners, with the cursor
  changing over each grip.
- **Shorter copy everywhere.** Descriptions on Instances, Content, and Settings
  are one line each and say the same thing they did before.

### From 0.3.1

- **Play repairs the instance before it launches.** Missing pieces are found
  with filesystem checks only — no network round trip — and then filled from
  Mojang's own metadata: the version-matched Java runtime, the version
  metadata, the client jar, any missing library, the asset index, missing game
  assets, and a Fabric-family loader. The launch continues by itself once the
  gap is closed, so a fresh machine, a half-finished download, or a deleted
  library is no longer a dead end. A gap Kaelis cannot fill on its own — a
  Forge or NeoForge loader — is reported with the reason instead of failing
  deep inside the game's log.
- **Minecraft's own telemetry is forced off.** Every launch rewrites the
  instance's `options.txt` to `telemetryOptIn:false` (and the legacy
  `snooperEnabled`) while preserving every other line and its order. Kaelis
  itself still collects nothing.
- **A configured Java that moved no longer fails a launch.** The configured
  path is tried first; when it no longer resolves, the instance runtime, the
  `PATH`, and then an installed JDK are used, and only a machine with none of
  those reports the problem by name.
- **Quieter idle timers.** The temp sweep runs every 15 minutes over an hour of
  grace instead of every 5, and a completed install writes a small marker so a
  healthy instance starts without walking its asset tree.

### From 0.3.0

- **Every platform has an installable build.** Windows keeps the portable ZIP
  and per-user setup. macOS now ships `Kaelis-macos-universal.dmg`, one image
  that holds the universal app and an Applications shortcut. Linux now ships
  `Kaelis-linux-x64.deb` for `apt install ./…` and
  `Kaelis-linux-x64.AppImage` for a single portable file; the tarball remains
  for a plain binary and desktop entry.
- **One tag builds, hashes, and serves all of them.** The release workflow
  produces every artifact from the same commit, writes one combined
  `SHA256SUMS.txt`, and the Pages deploy fetches all platforms before hydrating
  the page. The download cards show real sizes and hashes, and CI fails if any
  artifact link stops resolving.
- **No new runtime or daemon.** The DMG and `.deb` carry the same binary the
  tarball does. The AppImage adds only its `AppRun` wrapper and icon; it uses the
  desktop's GTK and app-indicator libraries instead of duplicating them, so the
  package stays the smallest form that still installs cleanly.

### From 0.2.12

- **Tray minimize and junk cleanup are no longer optional.** Both are core
  Kaelis behaviour, so Settings no longer offers a switch that can turn either
  one off. On Windows, minimize always hides to the tray; junk is erased at
  every start and after every game on every platform. A saved `false` in an
  older settings file is ignored, so an old file cannot re-enable the clutter.
- **“Erase” sits in the middle of its capsule.** The content action row used a
  top-aligned layout, which pushed the label above the button's centre while
  **Install** sat centred. The row now centres every action, and the destructive
  button's label is exactly 12 px from each side.
- **Shorter Settings copy.** The startup entry stands alone under **Startup**,
  automation labels fit one line, and the service note is one sentence. The
  retired window and cleanup switches leave no empty card behind.

### From 0.2.11

- **The instance card no longer says “Never played”.** An instance that has
  never been started shows only what it contains: its mod, pack, shader, and
  world counts. A played instance still shows its relative session time, and
  the counts read naturally — `1 pack · 1 world`, never `1 packs` or `1 worlds`.
- **Auto Erase Junk reaches ReplayMod and Forge logs.** Disposable cleanup now
  also clears the ReplayMod frame cache (recordings themselves stay), the
  `fml-client-latest.log` and `fml-server-latest.log` files Forge and NeoForge
  leave beside an instance, and Windows' `ehthumbs.db` thumbnail cache. Saves,
  recordings, mods, configs, screenshots, and unknown folders are untouched.
- **One less line of clutter.** The freed chip keeps the content row on a single
  baseline at every card height, so scanning a long instance list is quieter
  and slightly faster to read.

### From 0.2.10

- **Only Windows is offered the install action.** The update check and the
  release link remain everywhere, but macOS and Linux ship as archives that are
  unpacked deliberately, so they no longer show an **Update** label that could
  only answer "already up to date".
- **A failed swap restores the launcher.** If the verified build cannot be
  copied into place — an antivirus lock that outlasts the retry window, a file
  that vanished mid-swap — the script starts the existing executable instead of
  exiting silently, so a failed install never leaves the user with no window.
- **Updates install themselves.** The footer already said when a newer Kaelis
  existed; the version now carries an **Update** action. One click downloads
  the published Windows build, hashes it while it streams in, and refuses it
  unless the SHA-256 matches the checksum in the same release. Only then does
  the launcher write a short swap script, end itself instantly, and restart
  into the new version; a failed copy rolls the old executable back. Downloads
  verify every download, and an install inside a protected folder (such as
  `Program Files`) is reported instead of being half-replaced; the version
  link still opens the release page for those installs and for macOS and Linux.
  A stale staging file is deleted at the next start, so an interrupted attempt
  never accumulates in the temp folder.
- **The tray is dark and one click.** Windows paints tray menus itself, so
  Kaelis now sets the process-wide dark menu mode before the menu exists. The
  menu is **Show / Minimize**, **Play last instance**, one separator, and
  **Quit** — three actions, no submenus. The icon itself toggles the window,
  including a window that is minimised to the taskbar.
- **Minimize means tray.** The title-bar minimize button hides the window and
  trims its working set instead of adding a taskbar button. **Show / Minimize**
  in the tray does the same, and a single click restores the window. 0.2.10
  added a Settings toggle for this; 0.2.12 retired it, so minimize always uses
  the tray.
- **The detected loader is a real control-height pill.** Its height is the same
  as the combo box and every button beside it, with the text on the row's
  centre line, so Content no longer shows a short box floating above a toolbar.
- **Start with Windows, silently.** A Settings toggle adds one per-user
  sign-in entry that opens Kaelis hidden in the tray. It is a plain registry
  value — no service, no scheduled task, no splash, no window over the desktop —
  and it can also be changed with `kaelis --startup on` or `off`.
- **A reopened launcher still knows what is running.** Each game writes its
  process id and creation time when it spawns. On the next start those records
  are checked against the live process table, so the card shows Quit (not Play),
  a second JVM cannot open the same world, and Quit ends the adopted game.
  A normal launch still clears its record when the JVM exits.
- **Auto-clean is broader and safer.** It now also clears OS thumbnail files in
  content folders, the official launcher's account/profile files, `cache`,
  `.architectury-transformer` scratch, and typed-command history. It no longer
  deletes a `tmp…` folder it merely guesses at: saves, mods, configs,
  screenshots, and unknown folders always survive.
- **Content browsing is nearly twice as dense.** A result is now two lines:
  title plus provider/installed state, then author, downloads, loader support,
  and version. Descriptions and categories live in the hover and Details panel.
  The icon is 32 px, gutters are tighter, and the action area no longer overlaps
  long metadata, so a screenful holds roughly twice as many mods.
- **Update checks start themselves.** A background request asks GitHub for the
  newest tag after the first window is up. When it is newer, the footer version
  turns into a single-line link to that release. The check is anonymous, does
  not block the window, stays silent when offline, and never installs anything
  on its own.

### From 0.2.6

- **Quit ends the process now.** The tray's Quit and the title-bar close drop
  the tray icon and exit immediately instead of queuing a frame on a hidden
  window and unwinding every editor, worker, and runtime handle first. Settings
  are already written when they change and game logs are RAM-only, so nothing
  is lost, and no ghost icon is left in the notification area.
- **Play becomes Quit while the game runs.** A running instance's card turns
  its action into a red Quit, and the Overview's **Launch selected** does the
  same for the active instance. One click asks the launch task that already owns
  the JVM to end it — no process scan, no `taskkill` child, no wait for a window
  close — and the card returns to Play when the exit event lands, usually within
  a frame. A stop clicked while Java is still being prepared is kept and applied
  the moment the process exists.
- **Modrinth leads the catalogue.** Modrinth cards are listed before the
  CurseForge mirror in every order: Best match, Most downloaded, and Name A-Z.
  Download totals are not comparable between the two — the mirror counts every
  pack that ever embedded a project — so CurseForge can no longer outrank an
  exact Modrinth match. Duplicate projects still collapse to the Modrinth card.
- **A three-action tray.** Show Kaelis, Play last instance, and Quit, with one
  separator for a single glance. (0.2.7 forces the native menu dark and turns
  the first action into Show / Minimize.)

### From 0.2.5

- **Show Kaelis always appears, even over a running game.** Hiding no longer
  goes through egui's viewport at all: on Windows the real window is hidden with
  Win32, so the toolkit's visible/minimised state can never go stale and leave a
  blank frame behind. Every route — the tray menu, a left click on the tray
  icon, **Launch last instance**, a second launcher, or a Start-menu click —
  runs one native path that shows the window, restores it if minimised, lifts it
  above the game with a topmost round trip, and forces foreground through the
  game's input thread. Measured from a hidden window: back on screen in 119 ms.
- **Smart multi-instance power.** Every JVM Kaelis starts is registered with a
  governor. The game whose window owns the foreground runs at normal priority;
  every other instance drops to the idle priority class within 1.5 s and returns
  to normal the moment it is focused again. Nothing is suspended and no session
  is disconnected — a background instance simply stops competing with the one
  being played.
- **Deeper hibernation, fewer wake-ups.** Starting a game hides the launcher and
  empties its working set immediately; losing focus for 90 s does the same while
  the window stays open. The timer is armed once per focus loss and never
  re-armed, so an idle launcher truly schedules no frames. Restoring faults the
  pages back in on demand. Idle HTTP now keeps at most two sockets for 15 s
  instead of 90.
- **Auto Erase Junk reaches the last traces.** Mod download caches
  (`downloads/`), and the client's typed slash-command history are now removed
  with logs, crash dumps, loader caches, natives, server packs, heap dumps, and
  staging files — at every start, after every game, and from `--clean`.
- **Cleaner control rows.** Create is the one accent action in its row at the
  same height and width as Import/Export, Apply sits at control height, and the
  Overview account and release cards share one bottom line.

### From 0.2.4

- Tray restore first ran from the tray thread, the icon became a left-click
  target, and game-start hibernation used a working-set trim instead of only a
  hidden window.
- The HTTP pool was cut to two idle sockets with a 15 s timeout, and the create
  and apply rows were aligned to one control height.

### From 0.2.3

- **One copy of every game file.** Verified downloads are hard-linked into a
  content-addressed store before the next instance asks for them, so a second
  instance of the same version links the assets, libraries, client jar, and Java
  runtime instead of downloading or storing them again. Entries that no instance
  references are pruned; there is no copy, move, or second decompression. A
  store on another volume falls back to a normal download.
- **Reopening Kaelis always brings it back.** A second launch hands its arguments
  to the running window and exits in about 80 ms; the channel is retried for two
  seconds so a double-click during a cold start still lands, and a native window
  wake covers a lost channel. Clicking the tray icon itself restores the window,
  exactly like the tray action (now **Show / Minimize**), including while a game
  is running.
- **Auto Erase Junk found the rest.** Staging files are removed even when they
  keep their real name (`sodium.jar.part`), and the official launcher's UI state
  and saved Microsoft credential file no longer survive in an instance.
  `kaelis --clean [--json]` runs the whole pass headlessly. (0.2.5 also removed a
  crashed loader's `tmp…` folder by name; 0.2.7 no longer guesses and keeps every
  unfamiliar folder.)

### From 0.2.2

- **CurseForge is a real catalogue now.** Without a key, search reads the public
  mirror of the official v1 API — same paths, JSON, pagination, hashes, and
  dependency metadata as `api.curseforge.com` — so a typed name returns a page of
  projects instead of one exact match, and paging, resource packs, and shaders
  all work. An approved key in `CF_API_KEY` aims the identical calls at the
  official endpoint.
- **The named project ranks first.** Search asks for downloads order, because the
  endpoint's default order ignores relevance (`jei` used to return
  `seamless-ores` first).
- **Dependency graphs come for free.** Required mods install keyless, from the
  same file metadata the official API publishes.
- **Less traffic.** Catalogue pages are cached for a minute, and installs address
  files by their real id, which removes one metadata lookup per install.
- **Degrades, never empties.** If the mirror is unreachable, an exact project
  name, link, or id still resolves through the public index, and the launcher
  says so instead of showing an empty list.
- **A release republishes the site.** Publishing a tag now dispatches the Pages
  deploy, which fetches that release's downloads and hydrates the page, instead
  of waiting for a separate push.

<img width="1080" height="700" alt="Content studio" src="site/assets/app-content.png" />

