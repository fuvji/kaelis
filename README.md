<p align="center">
  <img width="96" height="96" src="site/assets/kaelis-mark.svg" alt="Kaelis">
</p>

<h1 align="center">Kaelis</h1>

<p align="center"><b>A fast, light native Minecraft launcher.</b><br>
Native Rust for Windows, macOS, and Linux.</p>

<p align="center">
  <a href="https://fuvji.github.io/kaelis/">Website</a> ·
  <a href="https://github.com/fuvji/kaelis/releases">Releases</a> ·
  <a href="CHANGELOG.md">Changelog</a> ·
  <a href="https://discord.gg/fvrdYzrQjq">Discord</a>
</p>

<p align="center">
  <img alt="Version" src="https://img.shields.io/badge/version-0.4.23-70a5ff">
  <img alt="Platforms" src="https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-2e70e8">
  <img alt="Idle CPU" src="https://img.shields.io/badge/idle%20CPU-0.00%25-3fb950">
  <img alt="License" src="https://img.shields.io/badge/license-proprietary-8b949e">
</p>

<p align="center">
  <a href="https://twitter.com/intent/tweet?text=Kaelis%20%E2%80%94%20a%20native%20Rust%20Minecraft%20launcher%20built%20for%20speed%20and%20a%20small%20footprint%2C%20with%200.00%25%20idle%20CPU.&hashtags=Kaelis,Minecraft,Rust&url=https%3A%2F%2Ffuvji.github.io%2Fkaelis%2F">Share <b>#Kaelis</b></a> ·
  <a href="https://www.reddit.com/submit?url=https%3A%2F%2Ffuvji.github.io%2Fkaelis%2F&title=Kaelis%20%E2%80%94%20a%20fast%2C%20light%20native%20Minecraft%20launcher">Reddit</a> ·
  <a href="https://github.com/fuvji/kaelis/stargazers">Star on GitHub</a>
</p>

<img width="1080" height="700" alt="Accounts tab: the active identity and every saved offline or Microsoft account" src="site/assets/app-accounts.png" />

Instances, mods, modpacks, resource packs, shaders, and accounts in one window.
Files stay local, nothing runs in the background, and the library is one screen
away.

**For contributors and agents:** [project brain](docs/brain/Kaelis%20Brain.md) ·
[agent contract](AGENTS.md).

## Features

| | |
| --- | --- |
| **Auto Erase Junk** | Logs, caches, and stale launcher state go at every start. Saves, mods, and configs never do. |
| **One copy of the game** | Verified files are hard-linked once, so a second instance costs MB, not 600 MB. |
| **Every loader** | Fabric, Quilt, Forge and NeoForge provision themselves; Forge and NeoForge run their official installer after a SHA-1 check. |
| **Auto-repair** | A missing JVM, jar, library, asset, or loader is refilled before the game starts. |
| **Required dependencies** | Every install resolves and downloads its dependency graph, on both catalogues. |
| **Verified mod updates** | Newest compatible release per mod, installed only after its hash matches. |
| **Keyless catalogue** | All of Modrinth and CurseForge. No API key, no account. |
| **Managed Java** | The runtime the version names, installed with the instance and before the first Play. |
| **Portable instances** | `.kaelis.zip` round trip, plus Prism/MultiMC, CurseForge, and `.mrpack` imports. |
| **Above-normal games** | Every JVM is promoted at spawn to Above normal priority and opted out of EcoQoS, while the launcher holds a 0.5 ms timer for as long as it runs. |
| **Runs in parallel** | Per-instance guards let different instances run at once. |
| **Reopens, never doubles** | One process, one tray icon. A second launch restores the window in ~120 ms. |
| **Hibernates while you play** | Hides and empties its working set; one tray click brings it back. |
| **Taskbar-friendly** | Keeps its taskbar button and Alt+Tab entry; the tray's Hide is opt-in. |
| **Starts with Windows** | Optional per-user entry, tray-hidden, no service or scheduled task. |
| **Survives a restart** | A running game still shows as running after the launcher reopens. |
| **Remembers your setup** | Window size and every remembered switch reopen as they were left. |
| **Updates in one click** | SHA-256 verified against the release, backed up, rolled back on failure. |
| **Private by default** | No telemetry, no daemon; tokens live in the OS keychain. |

**Auto Erase Junk never guesses.** It removes only what Minecraft or Kaelis
regenerates on the next launch: logs, crash dumps, loader and download caches,
extracted natives, staging files, OS thumbnail noise, and another launcher's
leftovers. Saves, mods, configuration, resource packs, shaders, screenshots,
options, and every folder it does not recognise stay. A symlinked instance root
is refused rather than followed, and a hostile folder cannot slow startup past
50,000 inspected entries. The first pass runs off the UI thread and after every
game; `kaelis --clean [--json]` runs it headless.

**The same bytes are stored once.** A verified file is hard-linked into
`<data>/content` by SHA-1 before any later instance asks for it, so a second
instance of the same version links 443 MB of assets, 66 MB of libraries, the
client jar, and the 100 MB Java runtime instead of downloading them. Deleting an
instance never damages another, and unreferenced entries are pruned.

## Content

Both catalogues are keyless. Modrinth is the official API; CurseForge is read
through the public mirror of its v1 API, with the same paths, JSON, pagination,
and file metadata as the official endpoint. Files come from the official CDN
with hash and required-dependency checks. An approved key in `CF_API_KEY` aims
the same calls at the official endpoint. Sites without an API are covered by
link and local-file import, never scrapers.

## Install

| Platform | Downloads |
| --- | --- |
| **Windows 10 / 11 · x64** | [Kaelis.exe](https://github.com/fuvji/kaelis/releases/latest/download/Kaelis.exe) — portable, no install · [Setup](https://github.com/fuvji/kaelis/releases/latest/download/Kaelis-Setup.exe) — per-user installer |
| **macOS 11+** | [Universal DMG](https://github.com/fuvji/kaelis/releases/latest/download/Kaelis-macos-universal.dmg) · [ZIP](https://github.com/fuvji/kaelis/releases/latest/download/Kaelis-macos-universal.zip) |
| **Linux · x64** | [.deb](https://github.com/fuvji/kaelis/releases/latest/download/Kaelis-linux-x64.deb) · [AppImage](https://github.com/fuvji/kaelis/releases/latest/download/Kaelis-linux-x64.AppImage) · [tar.gz](https://github.com/fuvji/kaelis/releases/latest/download/Kaelis-linux-x64.tar.gz) |

The Windows setup is optional: it installs per user, adds a Start menu shortcut
and uninstaller, and needs no administrator rights. The portable EXE remains the
default. No runtime to install, no account to create. The Windows build is
unsigned, so SmartScreen may ask once; the macOS build is ad-hoc signed, so
the first launch is right-click → Open. Verify before running:

```bash
shasum -a 256 -c SHA256SUMS.txt     # certutil -hashfile Kaelis.exe SHA256
```

Every artifact is listed in [SHA256SUMS.txt](https://fuvji.github.io/kaelis/downloads/SHA256SUMS.txt)
and the [URL & install index](https://fuvji.github.io/kaelis/downloads/KAELIS-LINKS.txt).

## Performance

Measured on one machine on 2026-11-10, 0.3.7, 0.4.5 and 0.4.6, with the same
`target/bench-lite.ps1` harness and three runs per build.

| Metric | 0.3.7 | 0.4.5 | 0.4.6 |
| --- | --- | --- | --- |
| `kaelis --version` | 62.5 ms | 63.0 ms | 63.1 ms |
| Window, empty data root | 285.3 ms | 288.8 ms | 296.8 ms |
| Working set, idle | 86.6 MB | 19.4 MB | 18.9 MB |
| Binary size | 16.44 MB | 16.43 MB | 16.45 MB |
| Idle CPU, window shown | 0.00% | 0.00% | 0.00% |

The real change is memory: **86.6 MB → 18.9 MB**, a 78% smaller idle working
set. Window and CLI times move by more than the difference between releases on
this host, so they are not presented as speedups. Binary size is within 20 KB
across all three builds. The native cache added in 0.4.6 removes a repeated
unzip after a version is prepared; it does not change window creation.

An idle launcher schedules no frames, and a hidden one is off the schedule
entirely. Window time moves with host load; working set and idle CPU are the
figures that stay put.

## Command line

Every screen has a headless equivalent. `--json` prints one machine-readable
document on stdout, so scripts and agents can parse it without a GUI.

| Command | Does |
| --- | --- |
| `kaelis` | Open the launcher |
| `kaelis --version [--json]` | Build identity, platform, site and checksum URLs |
| `kaelis --status [--json]` | Data root, instance and account counts, resolved Java |
| `kaelis --clean [--json]` | Erase junk, share legacy files, prune the cache |
| `kaelis --list-instances [--json]` | Every instance: id, name, version, loader, mods |
| `kaelis --list-versions [--show-alpha] [--show-beta] [--show-snapshots]` | Newest Mojang versions, stable by default |
| `kaelis --accounts [--json]` | Every saved identity and the active one |
| `kaelis --use-account <name>` | Switch the identity the next launch uses |
| `kaelis --offline <name> [--json]` | Offline profile and its skin head URL |
| `kaelis --play <instance> [--offline <name>]` | Launch with the managed runtime |
| `kaelis --check-updates <instance> [--json]` | Newest compatible mod version for every jar |
| `kaelis --update-mods <instance> [--json]` | Download, verify, and install those updates |
| `kaelis --install-mod <instance> <provider:project>` | Install a mod and its dependencies |
| `kaelis --repair <instance>` | Reinstall missing required dependencies |
| `kaelis --import-modpack <instance> <pack>` | Import an `.mrpack` or `.zip` pack |
| `kaelis --export-instance <instance> <out.kaelis.zip>` | Write one portable archive |
| `kaelis --import-instance <archive>` | Import it under a free id |
| `kaelis --duplicate <instance> [--with-worlds]` | Copy an instance; worlds are opt-in |

Exit codes are stable: `0` success, `2` bad arguments, anything else a runtime
failure. A second GUI launch hands its arguments to the running window.

## Accounts

Offline profiles need only a name. Microsoft sign-in needs no setup: it shows a
short code, opens the Microsoft page, and finishes when the page is approved —
no Azure registration, no client id, no secret. Every sign-in is exchanged
through Xbox Live → XSTS → Minecraft Services, so an account without Java
Edition is refused at sign-in rather than at launch. The refresh token lives in
the OS credential store; the access token stays in zeroising memory.

## What's new in 0.4.23

- **Erase stops a download at once.** Pressing Erase while an instance is still
  downloading cancels the transfer, closes the files, waits for the worker to
  stop and then removes the partial files and the instance folder. It covers
  vanilla, runtime, loader, Forge installer, launch-repair and content-switch
  downloads, and leaves no staging file behind.
- **Version changes launch cleanly.** The classpath is built from the version
  manifest plus the loader profile instead of every jar in `libraries/`, so a
  previous version's datafixer, ASM or LWJGL cannot shadow the new one. Saving a
  new version clears the old managed Java path, `resolve_java` rejects a managed
  runtime whose major does not match the new metadata, and repair re-checks the
  new version document so it installs the right Java before Play continues.
- **Content manager selection.** Installed rows now show a clear selected state
  (accent wash and left rail). Click selects one row, Ctrl/Cmd+click toggles,
  Shift+click selects a range, Select all marks the visible list; Esc or Clear
  clears it. A compact strip shows the selected count with Enable, Disable,
  Copy, Cut, Paste and Erase over a light in-app clipboard (copy duplicates
  under a free name, cut moves; nothing overwrites). Selection follows renames,
  drops deleted paths and follows pasted rows.
- **Deep-scan fixes.** Download batches stop at the first error or cancel
  instead of leaving workers running; the scan cache keeps at most 8 instances
  and never evicts the selected one; folder removal retries briefly on Windows
  while handles close.
- **Numbers (0.4.23 vs 0.4.22, CI Windows exe, 5 runs).** EXE 11,447,808 B
  vs 11,389,952 B (+0.51 %); setup 4,596,004 B vs 4,578,677 B (+0.38 %).
  Private memory 90.4 vs 95.1 MB empty and 91.1 vs 95.4 MB with 200 mods
  (−4.5 %); handles 406 vs 425; idle CPU 0.00 %; GUI window 168 vs 221 ms
  (200 mods 167 vs 173 ms); CLI 72 vs 70 ms. Startup and memory are lower;
  the 58 KB EXE growth is the new cancel and selection code.

## What's new in 0.4.22

- **Edit text with buttons or keys.** Every text field and text area has a
  compact row of thin, rounded buttons under it: **Select all**, **Copy**,
  **Cut**, and **Paste**. Select all always selects the whole field. Paste
  inserts at the cursor and keeps undo working. Ctrl/Cmd + A/C/X/V work in the
  same fields, and the focused field keeps them even while the pointer rests
  on a list row.
- **Paste what you copied.** A file copied in Explorer pastes its full path
  into the Import file, Java and artwork fields, and its name into search
  boxes. The artwork picture button is now **Paste image**; Ctrl/Cmd + V still
  pastes a copied picture as artwork when no text field has focus.
- **Faster first frame.** Instances, cards, accounts and automation load on a
  preload thread; the tray icon builds on its own thread on Windows; the DWM
  frame attributes and fullscreen-optimization flag are set off the UI thread.
- **Quieter updates.** On Windows a verified newer release is swapped into
  place for the next start without a restart or console.
- **Lighter start-up work.** The window icon is rasterised with scanline spans,
  and the executable embeds a DPI-aware, long-path-aware manifest.

## What's new in 0.4.21

- **Much smaller binaries.** The release profile now optimizes for size:
  `opt-level = "z"` with the existing fat LTO, one codegen unit,
  abort-on-panic and stripped symbols. The generated `windows-sys` bindings
  keep light optimization and 16 codegen units, because the size-tuned single
  unit stalled rustc 1.100.1 on the local Windows host. No code, UI or
  behavior change.
  Published sizes: EXE **11,369,472 B** (was 17,692,672 B in 0.4.20 and
  17,193,984 B in 0.4.19; −35.7 % / −33.9 %), setup 4,570,045 B (−27.2 % from
  0.4.20), macOS DMG 12,747,134 B (−30.7 %), macOS ZIP 11,080,237 B (−32.3 %),
  deb 5,969,424 B (−26.5 %), AppImage 7,756,280 B (−27.8 %), tar.gz 7,325,883
  B (−31.2 %). CLI, memory and idle stay flat; the bench rows are in the
  changelog.
- **Same current libraries as 0.4.20.** zip 9.10.1, tray-icon 0.29, rfd 0.18,
  resvg 0.51, qrcode 0.15, base64 0.23, sha1/sha2/md-5 0.11, windows-sys 0.101,
  CI actions v7/v8 and the Rust 1.100.1 pin.

## What's new in 0.4.20

- **Libraries on current releases.** `zip` 9, `tray-icon` 0.29, `rfd` 0.18,
  `resvg` 0.51, `qrcode` 0.15, `base64` 0.23, `sha1`/`sha2`/`md-5` 0.11 and
  `windows-sys` 0.101 replace the 0.4.x-era versions, with current `tokio`
  1.55.1, `rustls` 0.23.49, `webbrowser` 1.2.9 and other compatible crates.
  The lockfile drops from 634 to 625 packages, the app, archive and directory code share one
  `windows-sys` 0.101 instead of two versions, and the Linux tray no longer
  needs `libxdo` or its X11 library.
- **Rust 1.100.1 everywhere.** CI and release move from the pinned 1.89.0 to
  the compiler local builds already use, because current `tray-icon` and `rfd`
  need Rust 1.92 or newer.
- **Current CI actions.** `checkout` v7, `upload-artifact` v7,
  `download-artifact` v8 and the Pages actions v5/v6.
- **Benchmarked: flat, one size cost.** `tools/bench.ps1`, five runs on one
  host, 0.4.19 vs 0.4.20: CLI 62 ms → 62 ms, empty window 151 → 149 ms, 200
  jars 151 → 149 ms, private memory 89.9/90.8 → 90.1/91.0 MB, idle CPU 0.00 %
  on both. Startup, memory and idle are flat within noise; no speedup is
  claimed. The local binary grew from 17,381,888 to 18,464,768 B (+1,082,880 B)
  from the newer resvg text stack and windows-sys 0.101.

## What's new in 0.4.19

- **A richer aurora crystal.** The mark is now a 14-facet crystal: ice and sky
  on the crown, Kaelis blue and aurora teal on the shoulders, a bright mint and
  ice core, and violet and indigo toward the tip. It is regenerated for the app
  icon, installer, README, social card, every site mark (header, footer, icons)
  and the rebuilt film.
- **Calmer game priority.** A launched JVM is now promoted to Above normal
  priority instead of Realtime and High. The game stays ahead of ordinary
  desktop work and is less likely to starve the shell, audio or input than a
  Realtime or High process. The EcoQoS opt-out and the 0.5 ms scheduler tick
  stay. No new speed claim: this was not benchmarked.
- **Fresh captures and film.** The seven site app screenshots and the 26 s film
  were re-taken from the 0.4.19 build with the new mark.

## What's new in 0.4.18

- **A new look.** The logo is now an aurora crystal shard, regenerated for the
  app icon, installer, README, social card and every site asset. The product
  page is rebuilt around real in-game Minecraft screenshots from minecraft.net,
  a developer card (fuvji · epufk) and the measured numbers, with the benchmark
  lab and checksums kept.
- **A smaller window.** Kaelis opens at 960×600 instead of 1080×700 (minimum
  720×300), with a 164 pt sidebar (50 pt rail) and tighter margins, so most of
  a 1366×768 screen stays free.
- **Calmer chrome.** The brand plate above the menu bar is gone, and the
  "Filter these results" bar in Content is removed. Sort now lives in the
  Options row next to the search field.
- **Faster first frame.** The launcher reads its settings file once per start
  instead of twice, and the mod search debounce drops from 200 ms to 120 ms.
- **Shorter copy.** Labels, hints and account rows are trimmed to short lines.
- **Fresh captures.** All seven app screenshots on the site come from the
  0.4.18 build, so the gallery shows the compact window and the crystal mark.
- **New film.** The 26 s site film was rebuilt from the new captures and the
  aurora mark, with the same ambient score and captions.
- **Local bench, same host.** The 0.4.18 MinGW GNU build (Rust 1.100, 5 runs)
  measured 67 ms CLI, 169 ms empty window, 164 ms with 200 jars, 12.9/14.6 MB
  working set, 90.1/90.8 MB private and 0.00% idle CPU. That is a separate
  toolchain from the 0.4.15 MSVC row; no speedup is claimed.

## What's new in 0.4.17

- **Switch cleanup keeps the new file.** When a replacement reuses the name of a
  different old file in the same batch, the committed file stays. Stale entries
  that share a committed name are not disabled.
- **A failed commit rolls the batch back.** Files already replaced are restored
  from backups that are kept until the whole batch commits; temporary downloads
  that were not renamed are removed on error.
- **Version filters need `--list-versions`.** The `--show-snapshots`,
  `--hide-snapshots`, `--show-alpha` and `--show-beta` switches are rejected
  with another command instead of ignored.
- **Switch failure is tested.** One download in a two-file batch is forced to
  fail; the test asserts that both old files stay and no temporary file remains.

No new performance claim: the 0.4.15 five-run numbers remain the latest
measured host result.

## What's new in 0.4.16

- **Snapshots stay hidden by default.** `--list-versions` now lists stable
  releases unless `--show-snapshots` is passed, matching the GUI.
- **One batch, one commit.** The version switch downloads every replacement to a
  temporary name and verifies its hash. Final names change only after the whole
  batch passes, so a failed download leaves the old set intact. An old
  `.disabled` file is removed when its replacement is committed.
- **No unmeasured superlative.** The page now says "a fast, light native
  launcher" instead of "fastest, lightest"; no competitor benchmark exists.
- **Modrinth bulk updates, CurseForge fallback.** The bulk switch uses Modrinth's
  hash index. A CurseForge-only file with no Modrinth match is disabled rather
  than loaded against the target version.

No new performance claim: the 0.4.15 five-run numbers remain the latest
measured host result.

## What's new in 0.4.15

- **Content paints without the wait.** The browser now shows each catalogue as
  soon as it answers instead of holding the faster answer behind the slower one.
  A provider that does not answer within six seconds is reported while the
  other catalogue stays usable, and a finished instance scan is remembered so a
  return to Content shows its counts and installed list at once.
- **Snapshots are off by default.** The version list opens on stable releases.
  The snapshot, alpha and beta switches remain in Settings and the instance
  editor for anyone who wants development builds.
- **The Minecraft version is a real picker.** The instance editor lists the
  versions the Mojang manifest supplies, and saving a new version re-resolves
  every installed mod, resource pack and shader pack for it. Play installs the
  new game files, Java runtime and loader that are still missing.
- **The switch is one safe job.** It installs stable releases only, keeps an
  already disabled file disabled, and reports files left unchecked by the
  400-file cap. Play and Edit wait until it ends, so a game cannot start against
  half-switched content.
- **The acrylic request is gone.** The shell paints every pixel opaque, so the
  Windows 11 backdrop could not show through; the request only asked the
  compositor for a material. Removing it leaves the fastest solid path.
  Rounded corners, the dark theme and every colour stay the same.
- **Leaner build graph.** `libc` is a Unix-only dependency now, so the Windows
  build no longer links it. Every crate inherits one Rust version and licence
  file instead of repeating them.

Measured with `tools/bench.ps1` on one Windows x64 host, five runs on the final
0.4.15 binary: 60 ms `--version` (p95 65 ms), 159 ms warm empty window, 158 ms
with a 200-jar instance, 90.5–91.1 MB private, and 0.00 % idle CPU. The first
empty run was 419 ms cold, then 155–168 ms. The 0.4.14 comparison was
62 / 422 / 539 ms. The cold run matches that control, so no speedup is claimed.

## What's new in 0.4.14

- **The content follows the version.** Change an instance's Minecraft version or
  loader and every installed mod, resource pack and shader pack is re-resolved
  for the new target. Compatible builds are swapped after their SHA-1 check;
  files with no compatible build are disabled rather than left to crash the
  first launch, and the status line reports the count.
- **Acrylic glass instead of a painted panel.** The frameless window requests
  DWM's acrylic backdrop and dark material on Windows 11; Windows 10 keeps the
  painted surface and its rounded native region. The opaque shell hid the
  material; 0.4.15 removes the request.
- **Smoother corners.** Radii step up to 11/14/17/18 px with 12 px controls,
  and the shell fill is 90 % opaque so the material shows through. The palette
  is unchanged.

## What's new in 0.4.13

- **Java is installed with the instance.** Creating an instance now downloads
  the runtime its version names immediately after the game files, then installs
  the selected loader. Play waits until both finish, so the first launch no
  longer turns into a Java or Forge download, or races a second loader
  installer.
- **Older versions get the right JVM.** The runtime is chosen by the version's
  required Java major. Minecraft 1.19 gets Java 17 even when Java 21 is also
  installed; Java 8 folder names such as `jdk-1.8.0_202` are recognised. A
  second Install Java reuses the matching runtime instead of downloading it
  again.
- **Windows 10 gets rounded corners.** When DWM rejects Windows 11's corner
  preference, the borderless window is clipped to a DPI-scaled rounded region,
  refreshed on resize and released to a full rectangle when maximized. Windows
  11 keeps the compositor path.
- **No startup regression.** A nine-run interleaved comparison on one Windows
  host measured median startup at 568.6 ms (0.4.10), 508.3 ms (0.4.11) and
  498.7 ms (0.4.12), with p95 at 692.6/691.9/686.7 ms. The newer builds are not
  slower; the earlier 733 ms observation was run-to-run noise.

## What's new in 0.4.12

- **Rounded window corners are back.** Windows 11's compositor now clips the
  borderless launcher to the standard rounded-rectangle shape again. The
  invisible border and zero visible frame thickness stay, so the pale edge that
  prompted the 0.4.2 removal does not return. Windows 10 keeps its native square
  corners because the corner attribute does not exist there.
- **Visual-only release.** No new performance claim: this is a one-attribute
  restoration. The Windows EXE stays at 17,088,000 B, and the 0.4.11 startup,
  memory and idle figures remain the latest measured comparison.

## What's new in 0.4.11

- **Minimize goes to the tray.** The header's minimize control now takes the
  deliberate tray-hide path: the taskbar button leaves with the window, the
  tray icon stays, and Show restores it. On non-Windows targets the native
  minimized state remains because a hidden viewport there can stop processing
  the restore.
- **One TLS stack instead of two.** The HTTP clients built both rustls and the
  platform TLS backend through reqwest's defaults. They now use rustls only,
  while keeping HTTP/2, charset handling and macOS system-proxy support. The
  Windows EXE is 17,088,000 B, 66,048 B smaller than 0.4.10; the setup is
  6,001,184 B.
- **No speed win claimed.** The published 0.4.11 three-run comparison measured
  733 ms empty and 705 ms heavy, 90.6/91.0 MB private and 0.00% idle; 0.4.10
  measured 549/424 ms and 90.6/91.8 MB. Startup variance is high, but there is
  no measured startup, memory or idle-CPU improvement to claim.
- **The 0.4.10/0.4.9 comparison is flat.** On the same Windows host and
  `tools/bench.ps1` harness, three runs showed startup, private/working-set
  memory and idle CPU within run-to-run noise. No speed or memory win is
  claimed for 0.4.10.

## What's new in 0.4.10

- **A cleaner Instances list.** The `RUNNING` badge and the technical root-path
  row are gone. A live game still switches the card's Play button to Quit, so
  the state remains available without repeating it twice.
- **A clearer startup label.** **Run Kaelis on Startup** replaces “Start Kaelis
  when I sign in”; the per-user entry and its behaviour are unchanged.
- **Less dead weight.** The unused root `screenshots/` and `media/` copies are
  removed (the site keeps its optimized files), and the instance card no longer
  keeps a path string it never displayed. One compatible dependency patch was
  taken. No new performance number is claimed; this is a visual and cleanup
  release.

## What's new in 0.4.9

- **A clean no-Java instance repairs in the right order.** A truly empty Forge
  1.20.1 root has no `versions/1.20.1/1.20.1.json` yet, so asking the runtime
  installer for a JVM first failed with “The system cannot find the path
  specified” and never reached Forge. Kaelis now restores the client metadata
  and files, installs the JVM that metadata names, then runs the Forge
  installer. Verified against an empty root with no Java; the old “forge loader
  is not installed and needs its own installer” status is gone.
- **Regression coverage.** The repair stage order is asserted without network,
  and an ignored real-network test installs Java, vanilla 1.20.1 and Forge on
  a clean root and requires readiness to be clean.
- **macOS release runner.** The release workflow now uses `macos-26-intel`; the
  temporary manual macOS artifact workflow is removed. Its universal build is
  pinned to Rust 1.89.0: the GUI toolkit reaches `objc2` 0.4.1 through
  `winit` 0.29, and that crate no longer compiles on the current stable
  toolchain. The app itself is unchanged.
- **No new performance claim.** This is a correctness release.

## What's new in 0.4.7

- **Forge and NeoForge install and launch.** Choosing either loader used to set
  the label and stop; Play answered “forge loader is not installed and needs
  its own installer”. Kaelis now resolves the build (Forge’s recommended/latest
  table, or either loader’s full Maven list — including NeoForge 1.20.1’s
  legacy `net.neoforged:forge` coordinate), downloads the official installer,
  verifies its published SHA-1, runs it headlessly inside the instance, and
  reads the launch profile it writes. `${library_directory}` is expanded, so
  Forge’s `-p` module path resolves and the game starts.
- **A partial loader is never launched.** A profile counts as installed only
  when it names this Minecraft version and every library plus the patched
  client jar are on disk. Anything less is repaired by the same pass that
  already refills Java and the vanilla files.
- **One readiness path.** New, imported, and repaired instances now agree on
  what “launchable” means, including Forge and NeoForge; the status line names
  the real gap instead of asking for a manual installer.
- **A lighter build graph.** Archive reading and writing now asks `zip` for
  Deflated content only, so the unused LZMA, Bzip2, Zstd and AES backends no
  longer compile. No runtime or binary-size number is claimed.
- **No new performance claim.** This is a correctness release. The 0.4.6
  measurements remain the reference; nothing was benchmarked for 0.4.7.

## What's new in 0.4.6

0.4.6 resumes the 0.4.x line requested for the product; the 0.5.0 and 0.6.0
notes below are kept as history.

- **A compact aurora page.** The product page is a tighter single column of
  information with a slow, GPU-composited aurora behind it, a three-across
  preview grid, two-across feature and performance rows, and no oversized
  share block. It still loads nothing from a third party.
- **Packaging reads the real version.** The Linux and macOS packaging scripts
  read the workspace manifest instead of a crate manifest that only says
  `version.workspace = true`, so AppImage, DMG and bundle metadata no longer
  fall back to an empty or placeholder version.
- **Measured again.** 0.4.6: 297 ms to a window, 63 ms for `--version`, 18.9 MB
  idle working set and 0.00% idle CPU, from the same harness as 0.4.5.

## What's new in 0.6.0

- **Natives unpack once.** The first launch of a version extracts its LWJGL,
  JNA and Netty natives into a cache keyed by the version document and each
  native jar's size and mtime. Later launches reuse the directory instead of
  unzipping the same jars again; a changed jar produces a new key, so stale
  DLLs are never reused, and extraction is published with one rename so a
  cancelled launch leaves no half-written cache behind.
- **The benchmark table is visual.** The product page charts the measured
  0.3.7 → 0.4.6 numbers, keeps all seven real screenshots, and reveals sections
  on scroll without a framework or a third-party request.
- **Sponsorship is direct and labelled.** GitHub Sponsors is linked from the
  repository and the page, with one hand-reviewed sponsor slot and no ad
  script, cookie or affiliate redirect.

Full history in [CHANGELOG.md](CHANGELOG.md).

## What's new in 0.5.0

- **Realtime games.** A launched JVM is promoted to `REALTIME_PRIORITY_CLASS`
  and, when the desktop refuses that privilege, to `HIGH_PRIORITY_CLASS`. It is
  also opted out of EcoQoS, so a backgrounded game keeps the fast cores.
- **A 0.5 ms tick.** The scheduler resolution is locked for exactly the life of
  the game and released on every exit path, with a 1 ms `timeBeginPeriod`
  fallback.
- **Leaner JVM flags.** Parallel reference processing, no shared `hsperfdata`
  mapping, and HotSpot's own region, survivor, and thread ergonomics. GC pause
  targets and explicit-GC suppression stay out because they are unmeasured.
- **Instant first frame.** The older-build scan moved off the window thread.

Full history in [CHANGELOG.md](CHANGELOG.md).

## Licence

Proprietary · © 2026 Kaelis Labs · [@epufk](https://github.com/fuvji)

Free to download and use. Not free to redistribute, modify, or repackage. See
[LICENSE](LICENSE).

Kaelis is not affiliated with Mojang Studios, Microsoft, Modrinth, or
CurseForge. Minecraft is a trademark of Mojang Studios.
