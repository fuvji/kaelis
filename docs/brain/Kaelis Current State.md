---
type: reference
summary: Current Kaelis release, repo, site, dependency and open-item snapshot.
project: Kaelis
created: 2026-11-10
last_touched: 2026-12-11
title: Kaelis Current State
tags:
  - kaelis
  - state
status: active
updated: 2026-12-11
---

# Kaelis Current State

> [!info] Snapshot
> Latest published release **v0.4.14** (2026-11-29). **v0.4.15 is prepared** in
> the workspace and waits for the protected GitHub push and tag. It streams
> Content answers, caches a completed scan, defaults snapshots off, makes the
> instance version a picker, removes the hidden acrylic request and makes the
> content switch stable-only and single-flight.

## Repo

- Branch `main` has two local 0.4.15 commits: `73bc885` (feature) and `ac731fb`
  (switch hardening and benchmark labels). Neither is pushed yet.
- `origin/main` is still `c006683`, the 0.4.14 site commit.
- Latest tag: `v0.4.14` at `d901eca` (2026-11-29).
- The 0.4.15 push is blocked on a GitHub browser verification. The shared
  terminal is waiting at `git push origin main`; no tag exists yet.
- Local gates passed on 2026-12-11: `cargo fmt --all -- --check`,
  `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D
  warnings`, and `cargo build --release -p kaelis-launcher`.
- The final local Windows binary is 16,638,464 B. It is a Rust 1.100 build, not
  the Rust 1.89 CI asset; record the published size after the tag.
- `cargo test --workspace` covers 9 switch tests, including the disabled-file
  staging, the `version_types: ["release"]` body and the skipped-file summary.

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

- Committed page: `softwareVersion` 0.4.15, footer v0.4.15, sitemap lastmod
  2026-12-11. The published page is still v0.4.14 until the push deploys it.
- The committed hash and size slots still carry the 0.4.14 assets. Replace them
  with the v0.4.15 release values and update `site/downloads/SHA256SUMS.txt`
  after the tag publishes.
- Pages hydrates from `releases/latest`; the release event dispatches a fresh
  deploy. A short window can show 0.4.15 text beside 0.4.14 digests; that is
  hydration, not a stale committed sheet.
- Smart picker and direct rows still cover Windows EXE/setup, macOS DMG/ZIP and
  Linux `.deb`/AppImage/`tar.gz`. No Windows ZIP.
- One inline document, no third-party request, no analytics. Seven 1080×700
  views remain from 0.4.6; the Content and editor surfaces were re-captured from
  0.4.15 on 2026-12-11 and look correct.
- The site still uses the “fastest, lightest” positioning. No competitor run
  exists, so there is **no top-1 claim**; the page keeps measured local numbers
  only.

## Environment

- Local MSVC Rust is installed. `cargo`, `rustc` and the Visual Studio C++ build
  tools run on this host. CI still pins Rust 1.89.0 for release builds.
- Obsidian vault: `C:\Users\Admin\Documents\Obsidian Vault`, brain at
  `01-Projects/Kaelis/Brain`. Sync with the explicit `-VaultPath` argument.
- The GitHub app is connected as `github_ortol-downby` (fuvji). Git itself has no
  cached HTTPS credential; the browser verification is the remaining blocker.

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
  0.4.15 ships without them.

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

- Complete the GitHub browser verification so the two local commits push.
  Then wait for CI green, tag `v0.4.15`, publish, and verify assets, checksums
  and Pages.
- Run one real version switch on a test instance (not user data): 40 mods and a
  shader pack from 1.20.1 Fabric to 1.21.4 NeoForge; record replaced, current and
  disabled counts and a first launch. The unit tests cover the planning and
  staging rules, not a live Modrinth answer.
- Confirm a second Content search replaces the first page in the running app.
  The reset is in code; no automated UI test drives two queries.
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
