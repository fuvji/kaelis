---
type: index
summary: Index of Kaelis architecture, release, benchmark, web, decision, roadmap and current-state notes.
project: Kaelis
created: 2026-11-10
last_touched: 2026-12-29
title: Kaelis Brain
tags:
  - kaelis
  - index
  - project
status: active
updated: 2026-12-29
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

- Current release: **v0.4.18** (2026-12-29) — see [[Kaelis Current State]]
  for the tag, run IDs and asset digests.
- Workspace: **0.4.18** — aurora crystal mark, compact 960×600 default window
  (minimum 720×300, sidebar 164 pt / rail 50 pt), no brand plate above the menu
  bar, no "Filter these results" bar (Sort in the Options row), one settings
  read per start, 120 ms search debounce, shorter in-app copy, and a new
  Horizon-inspired single-page site with generated in-game scenes, app gallery,
  benchmark lab, checksums and a fuvji · epufk developer card.
- Product page: https://fuvji.github.io/kaelis/ (0.4.18 copy on main; the
  release-triggered Pages deploy refreshes the live page and hashes).
- Private full-source mirror: `fuvji/kaelis-backup` (private repository, full
  history and tags). The public `fuvji/kaelis` stays public because Releases and
  Pages serve the site and binaries.
- Standing rule: every finished change is committed, released, verified on the
  live page and mirrored to the private backup.
- Local Windows build: 16,638,464 B (Rust 1.100, 0.4.15). Published Rust 1.89
  EXE: 17,188,864 B, 4,608 B above 0.4.16; no size reduction is claimed.
- `tools/bench.ps1`, five runs, 2026-12-11, final local build: 60 ms CLI (p95
  65 ms), 159 ms warm empty window, 158 ms with 200 jars, 90.5/91.1 MB private,
  0.00 % idle. The first empty run was 419 ms cold, then 155–168 ms. 0.4.14 was
  62 / 422 / 539 ms and 91.1/91.8 MB. The cold run matches the control; no
  speedup is claimed.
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
