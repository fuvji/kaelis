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
- `GLASS` is 90 % opaque black (alpha 230) and `GLASS_LIGHT` alpha 232, so the
  DWM backdrop shows through. `platform.rs` asks for the acrylic system backdrop
  and the immersive dark mode; the UI never paints an opaque sheet over them.

## Content switch

`kaelis-api/src/switch.rs` turns an instance's version or loader edit into a
content migration:

- `plan` scans `mods/`, `resourcepacks/` and `shaderpacks/`, hashes each file,
  and asks Modrinth's bulk `version_files/update` endpoint for the newest build
  that matches the target version and loader.
- `apply` downloads every planned replacement, verifies its SHA-1, swaps it in,
  and renames files with no target build to `.disabled` instead of deleting
  them.
- A vanilla target disables every mod; the plan is bounded by file count so a
  huge folder cannot stall the worker.
- The GUI calls it from `reconcile_content` after a save changes the version or
  loader, off the UI thread, and reports moved, kept and disabled counts.

The web uses a separate 6/10/14/20/28/999 px scale. See [[Kaelis Web System]].

## Links

- [[Kaelis Build And Release]]
- [[Kaelis Decisions]]
- [[Kaelis Brain]]
