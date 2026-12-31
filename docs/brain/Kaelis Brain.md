---
type: index
summary: Index of Kaelis architecture, release, benchmark, web, decision, roadmap and current-state notes.
project: Kaelis
created: 2026-11-10
last_touched: 2026-12-31
title: Kaelis Brain
tags:
  - kaelis
  - index
  - project
status: active
updated: 2026-12-31
---

# Kaelis Brain

Shared project memory for humans and agents. This folder is the source of truth;
copy it into Obsidian with
`tools/sync-brain.ps1 -VaultPath "<vault>" -Subfolder "01-Projects/Kaelis/Brain"`.

> [!important] Operating rule
> If a version, benchmark, command or release detail changes, update the matching
> note here in the same change.

## Map

- [[Kaelis Architecture]] — crates, data flow, safety boundaries.
- [[Kaelis Repo Graph]] — crate, runtime, release and web edges.
- [[Kaelis Build And Release]] — build, test, tag, artifact and Pages flow.
- [[Kaelis Benchmark Protocol]] — how to measure and what the numbers mean.
- [[Kaelis Web System]] — page structure, radius scale, aurora, charts.
- [[Kaelis Decisions]] — decisions that should not be re-litigated by accident.
- [[Kaelis Roadmap]] — next measurable improvements.
- [[Kaelis Current State]] — latest release, commit, site and open items.

## Current snapshot

- Current release: **v0.4.21** (2026-12-31) — see [[Kaelis Current State]]
  for the tag, run IDs and asset digests.
- Workspace: **0.4.21** — size release on the 0.4.20 dependency set: the
  release profile uses `opt-level = "z"` with fat LTO, one codegen unit,
  abort-on-panic and stripped symbols; generated `windows-sys` keeps
  `opt-level = 1` and 16 codegen units because the size-tuned single unit
  stalled rustc 1.100.1 on the local Windows host. No code, UI or copy
  change. Published EXE
  17,692,672 B → 11,369,472 B (−6,323,200 B, −35.7 %), and 0.4.19's
  17,193,984 B is −5,824,512 B (−33.9 %). `zip` 9.10.1, `tray-icon` 0.29,
  `rfd` 0.18, `resvg` 0.51, `qrcode` 0.15, `base64` 0.23, `sha1`/`sha2`/`md-5`
  0.11, `windows-sys` 0.101, CI actions v7/v8, Rust 1.100.1; `eframe`/`egui`
  0.28 and `reqwest` 0.12 stay for separate migrations.
- Product page: https://fuvji.github.io/kaelis/ (0.4.21 copy on main; the live
  copy is hydrated from the release).
- Private full-source mirror: `fuvji/kaelis-backup` (private repository, full
  history and tags). The public `fuvji/kaelis` stays public because Releases and
  Pages serve the site and binaries.
- Standing rule: every finished change is committed, released, verified on the
  live page and mirrored to the private backup.
- Published Windows EXE: **0.4.21 = 11,369,472 B** (−6,323,200 B / −35.7 % vs
  0.4.20's 17,692,672 B; −5,824,512 B / −33.9 % vs 0.4.19's 17,193,984 B).
  Setup 4,570,045 B, DMG 12,747,134 B, macOS ZIP 11,080,237 B, deb 5,969,424 B,
  AppImage 7,756,280 B, tar.gz 7,325,883 B (all 24–34 % smaller than 0.4.19;
  26.5–32.3 % smaller than 0.4.20). The local
  MinGW release build stalled on generated windows-sys crates with `opt-level
  = "z"` before the per-package override; CI is the build gate.
- `tools/bench.ps1`, five runs, 2026-12-31, **published EXEs** (MSVC CI builds)
  on one host, 0.4.19 / 0.4.20 / 0.4.21: CLI 59.9 / 62.0 / 62.1 ms; 200-jar
  window 138.7 / 145.7 / 150.0 ms (0.4.21 clean samples 141.5–154 ms); private
  90.2 / 90.6 / 90.4 MB empty, 90.8 / 90.7 / 91.0 MB heavy; idle 0.00 % on all.
  CLI, memory and idle are flat within noise. 0.4.21 empty-window medians
  (220.5 / 329.2 / 300.4 ms) and 200-jar medians (150.0 / 154.0 / 472.6 ms)
  were polluted by another build on the host; clean samples were 141.5–157.6
  ms, so no startup claim is made; the real result is the size drop. Local MinGW rows stay separate: 0.4.19 62.3 ms
  CLI / 151.2 ms empty / 17,381,888 B; 0.4.20 61.8 ms / 149.0 ms / 18,464,768 B.
- Historical `bench-lite` memory: **18.9 MB**, down from 86.6 MB on 0.3.7.
  The site labels those 297 ms / 18.9 MB figures as the 0.4.6 bench-lite run.
- Repo: https://github.com/fuvji/kaelis

## Update checklist

1. Change code or content.
2. Run the checks in [[Kaelis Build And Release]].
3. Update [[Kaelis Current State]] and any affected note.
4. Commit and push.
5. Sync the brain to Obsidian.

## Links

- [[Kaelis Current State]]
- [[Kaelis Roadmap]]
- [[Kaelis Decisions]]
