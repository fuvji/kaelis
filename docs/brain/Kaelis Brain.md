---
type: index
summary: Index of Kaelis architecture, release, benchmark, web, decision, roadmap and current-state notes.
project: Kaelis
created: 2026-11-10
last_touched: 2026-11-29
title: Kaelis Brain
tags:
  - kaelis
  - index
  - project
status: active
updated: 2026-11-29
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

- Latest release: **v0.4.13** (2026-11-16).
- Workspace: **0.4.13** — instance setup now finishes on its own: vanilla files,
  then the version-matched Java runtime, then the selected loader. The JVM
  follows `javaVersion.majorVersion`, and Windows 10 gets a DPI-scaled rounded
  region when DWM rejects Windows 11's corner preference.
- Product page: https://fuvji.github.io/kaelis/ (live at v0.4.13).
- Correctness release: no new startup, memory, idle-CPU or size claim. The
  Windows EXE is 17,098,752 B, 10,752 B above 0.4.12.
- Historical `bench-lite` memory: **18.9 MB**, down from 86.6 MB on 0.3.7.
- 0.4.13 interleaved audit (nine rotated runs, one session): median startup
  568.6 ms (0.4.10), 508.3 ms (0.4.11), 498.7 ms (0.4.12) with p95 of
  692.6/691.9/686.7 ms. The newer builds are not slower; the 733 ms reading was
  run-to-run noise.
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
