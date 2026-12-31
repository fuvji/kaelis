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

- Current release: **v0.4.20** (2026-12-31) — see [[Kaelis Current State]]
  for the tag, run IDs and asset digests.
- Workspace: **0.4.20** — dependency refresh: `zip` 9.10.1, `tray-icon` 0.29,
  `rfd` 0.18, `resvg` 0.51, `qrcode` 0.15, `base64` 0.23, `sha1`/`sha2`/
  `md-5` 0.11, `windows-sys` 0.101, current compatible patches, CI actions
  v7/v8, and Rust 1.100.1. zip 9 fallible entry names and the resvg 0.51
  `FontdbResolver` are the only code changes. `eframe`/`egui` stay on 0.28 and
  `reqwest` on 0.12 (separate migrations in the roadmap). No UI, copy or site
  layout change; the 0.4.19 14-facet crystal, Above normal priority, compact
  960×600 window and Horizon-style site stand.
- Product page: https://fuvji.github.io/kaelis/ (0.4.20 copy on main; the live
  copy is hydrated from the release).
- Private full-source mirror: `fuvji/kaelis-backup` (private repository, full
  history and tags). The public `fuvji/kaelis` stays public because Releases and
  Pages serve the site and binaries.
- Standing rule: every finished change is committed, released, verified on the
  live page and mirrored to the private backup.
- Local Windows build: 18,464,768 B (Rust 1.100.1, MinGW GNU, 0.4.20), up
  1,082,880 B from 0.4.19's 17,381,888 B (resvg 0.51 text stack,
  windows-sys 0.101). Published 0.4.20 EXE: 17,692,672 B (Rust 1.100.1), up
  498,688 B (+2.9 %) from 0.4.19's 17,193,984 B. No reduction is claimed; the
  next round must win it back.
- `tools/bench.ps1`, five runs, 2026-12-31, local MinGW GNU builds, 0.4.19 →
  0.4.20: CLI 62 → 62 ms (p95 85 → 101 ms), empty window 151 → 149 ms, 200 jars
  151 → 149 ms, working set 15.7/13.1 → 14.6/16.8 MB, private 89.9/90.8 →
  90.1/91.0 MB, 401/402 handles, 0.00 % idle on both. Flat within noise; the
  only real delta is +1.08 MB binary size. Separate toolchain from the 0.4.15
  MSVC row; no speedup is claimed.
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
