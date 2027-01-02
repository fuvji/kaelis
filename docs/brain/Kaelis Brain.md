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

- Current release: **v0.4.23** (2027-01-02) — see [[Kaelis Current State]]
  for the tag, run IDs and asset digests.
- Workspace: **0.4.23** — Erase cancels a live install/download and removes the
  partial tree with no temp files; version changes rebuild the classpath from
  the version manifest, drop a mismatched managed Java and re-check repair
  stages; installed content gets a real selection model (accent wash + rail,
  Ctrl/Shift click, Select all, count strip with Enable/Disable/Copy/Cut/Erase/
  Clear/Paste, non-overwriting paste); download batches stop on first error,
  scan cache holds 8, erase retries. Same 0.4.21 size profile and libraries as
  0.4.22 (Rust 1.100.1; `eframe`/`egui` 0.28 and `reqwest` 0.12 stay for
  separate migrations).
- Product page: https://fuvji.github.io/kaelis/ (0.4.23 copy on main; the live
  copy is hydrated from the release).
- Private full-source mirror: `fuvji/kaelis-backup` (private repository, full
  history and tags). The public `fuvji/kaelis` stays public because Releases and
  Pages serve the site and binaries.
- Standing rule: every finished change is committed, released, verified on the
  live page and mirrored to the private backup.
- Published Windows EXE: **0.4.23 = 11,447,808 B** (+57,856 B / +0.51 % vs
  0.4.22's 11,389,952 B); setup 4,596,004 B (+17,327 B / +0.38 %). Other
  artifact sizes in [[Kaelis Current State]]. Local clippy is not installed on
  this host; CI is the lint gate. Local GNU 1.101.0 release exe was 11,876,352 B.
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
