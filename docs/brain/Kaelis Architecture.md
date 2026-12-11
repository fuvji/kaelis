---
type: reference
summary: Kaelis Rust workspace, data flow, storage, safety boundaries and native UI geometry.
project: Kaelis
created: 2026-11-10
last_touched: 2026-11-10
title: Kaelis Architecture
tags:
  - kaelis
  - architecture
status: active
updated: 2026-11-10
---

# Kaelis Architecture

Kaelis is a native Rust workspace. The UI is immediate-mode egui; no web runtime
is embedded in the launcher.

## Workspace

| Crate | Responsibility |
| --- | --- |
| `kaelis-core` | instance metadata, JVM flags, automation, junk cleaner, RAM-only logs, handoff, memory sweeper |
| `kaelis-api` | Mojang versions, Modrinth/CurseForge, downloads, Fabric/Quilt meta, Forge/NeoForge installers, mrpack, portable archives, repair, hashing, auth, launch, content switch |
| `kaelis-gui` | egui shell, content studio, editor, accounts, settings, tray, brand mark |
| `kaelis-launcher` | CLI and desktop entry point |

## Data flow

```
settings.json / instances/*.json
        │
        ├── kaelis-gui ──> user actions
        │
        └── kaelis-api ──> Mojang / Modrinth / CurseForge / CDN
                                  │
                                  └── verified files ──> content-addressed store
                                                          └── hard links per instance
```

Instances are plain JSON under the platform data root. `KAELIS_DATA_DIR`
relocates all state; each root has its own single-instance guard.

## Safety boundaries

- Downloads are hash-verified while streaming; a failed check never installs.
- Archive and image decodes are size-bounded.
- Junk cleanup removes only regenerable files and refuses a symlinked root.
- Microsoft refresh tokens use the OS keychain; access tokens stay in zeroising
  memory.
- No telemetry, no daemon, no persistent event log.
- A running game is registered with pid + creation time so a reopened launcher
  can adopt it without guessing.

## UI geometry

Native shape tokens live in `crates/kaelis-gui/src/lib.rs`:

- `CORNER_SM = 11`, `CORNER_MD = 14`, `CORNER_LG = 17`, `CORNER_XL = 18`.
- `CONTROL_RADIUS = 12`, `CONTROL_HEIGHT = 26`.
- No hard 90° panel corners; separators are flat surfaces and hairlines.
- `GLASS` is 90 % opaque black (alpha 230) and `GLASS_LIGHT` alpha 232; the
  alpha blends against the painted backdrop, not the desktop. The window surface
  stays opaque, so `platform.rs` sets only the immersive dark mode and no DWM
  material. The 0.4.14 acrylic request could not show through and was removed
  in 0.4.15.

## Content browser

- Modrinth and CurseForge search in separate tasks. The first answer replaces
  the list and paints at once; a later answer merges through
  `ModSearchResults::absorb`, which keeps Modrinth first and collapses the same
  project from both catalogues.
- A provider that misses six seconds is reported as unavailable. The other
  catalogue stays usable; the bound only ends a spinner, it does not delay a
  successful answer.
- A completed instance scan and its content library are cached per instance for
  the session. Selecting that instance again paints the counts and installed
  list immediately while a fresh scan runs on the blocking pool.
- The instance editor's Minecraft field is a combo box over the Mojang manifest.
  Saving a new version or loader runs the content migration; Play repairs missing
  game files, Java and loader first.

## Content switch

`kaelis-api/src/switch.rs` turns an instance's version or loader edit into a
content migration:

- `plan` scans `mods/`, `resourcepacks/` and `shaderpacks/`, hashes each file,
  and asks Modrinth's bulk `version_files/update` endpoint for the newest build
  that matches the target version and loader. The body sends
  `version_types: ["release"]`; a beta or alpha build cannot enter the plan.
- `apply` validates the provider name **before** appending `.disabled`, so an
  already disabled file can be replaced without failing the whole batch. It
  downloads every planned replacement, verifies its SHA-1, swaps it in, and
  renames files with no target build to `.disabled` instead of deleting them.
- A vanilla target disables every mod; the plan is bounded by 400 files per
  channel and reports the skipped count instead of calling them compatible.
- The GUI calls it from `reconcile_content` after a save changes the version or
  loader, off the UI thread. `switching_instance` makes it single-flight; Play
  and Edit wait until the `ContentSwitched` event clears it. A second switch
  cannot race the first, and a running game blocks the switch.

The web uses a separate 6/10/14/20/28/999 px scale. See [[Kaelis Web System]].

## Links

- [[Kaelis Build And Release]]
- [[Kaelis Decisions]]
- [[Kaelis Brain]]
