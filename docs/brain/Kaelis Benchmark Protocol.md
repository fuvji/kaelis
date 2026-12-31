---
type: reference
summary: Same-harness Kaelis measurements, honest claims and chart rules.
project: Kaelis
created: 2026-11-10
last_touched: 2026-12-31
title: Kaelis Benchmark Protocol
tags:
  - kaelis
  - benchmarks
  - performance
status: active
updated: 2026-12-31
---

# Kaelis Benchmark Protocol

## Harness

`target/bench-lite.ps1` (local scratch; not committed):

- 3 runs per build.
- `--version` time, process start to `MainWindowHandle`, idle working set after
  2.5 s, idle CPU over 1 s.
- Empty data root per run; process stopped in `finally`.
- Median reported, not mean.

The older `tools/bench.ps1` used a different method and is historical only. Do
not put its rows beside `bench-lite` rows.

## Latest same-harness data

Measured 2026-11-10 on one Windows x64 host:

| Release | Memory | Startup | CLI |
|---|---:|---:|---:|
| 0.3.7 | 86.6 MB | 285.3 ms | 62.5 ms |
| 0.4.5 | 19.4 MB | 288.8 ms | 63.0 ms |
| 0.4.6 | **18.9 MB** | 296.8 ms | 63.1 ms |

**The real result is memory: −78%.** Startup and CLI move by more than the
difference between builds; call them flat/noise.

Binary size: 16.44 / 16.43 / 16.45 MB — within 20 KB.

## Release comparison (`tools/bench.ps1`)

This committed harness is **not comparable** with the older `bench-lite` rows:
3 runs, 5 s settle, 10 s CPU sample, empty and 200-mod fixtures. Do not put both
datasets in one chart.

| Release | CLI | Empty | Heavy | Private | Idle |
|---|---:|---:|---:|---:|---:|
| 0.4.9 | 62 ms | 446 ms | 434 ms | ~91.0 MB | 0.16 / 0.00% |
| 0.4.10 | 62 ms | 549 ms | 424 ms | 90.6 / 91.8 MB | 0.16 / 0.31% |
| 0.4.11 | 67 ms | 733 ms | 705 ms | 90.6 / 91.0 MB | 0.00 / 0.00% |
| 0.4.14 | 62 ms | 422 ms | 539 ms | 91.1 / 91.8 MB | 0.00 / 0.00% |
| 0.4.15 | 60 ms | 159 ms (first 419) | 158 ms | 90.5 / 91.1 MB | 0.00 / 0.00% |
| 0.4.18 | 67 ms | 169 ms | 164 ms | 90.1 / 90.8 MB | 0.00 / 0.00% |
| 0.4.19 | 62 ms | 151 ms (first 468) | 151 ms | 89.9 / 90.8 MB | 0.00 / 0.00% |
| 0.4.20 | 62 ms | 149 ms (first 2016) | 149 ms | 90.1 / 91.0 MB | 0.00 / 0.00% |

0.4.18 was measured on 2026-12-29; 0.4.19 (baseline `target/baseline-0.4.19.exe`,
17,381,888 B, sha256 `9c0ccdf4…`) and 0.4.20 (`target/after-0.4.20.exe`,
18,464,768 B, sha256 `a013a4e3…`) on 2026-12-31. All three are local MinGW GNU
Rust 1.100.1 builds, five runs each on one host with the same fixtures. The
0.4.19 → 0.4.20 result is flat on startup, memory and idle; CLI p95 rose from
85 to 101 ms because the first CLI sample was cold (100.7 ms), and one 0.4.20
empty first run was cold (2,016 ms) and one 200-jar run spiked to 338 ms. The
only real delta is size: +1,082,880 B (+6.2 %) from the newer resvg text stack
and windows-sys 0.101. No speedup is claimed.

### Published EXEs (MSVC CI builds, one host)

| Release | EXE bytes | CLI | Empty | 200 jars | Private | Idle |
|---|---:|---:|---:|---:|---:|---:|
| 0.4.19 | 17,193,984 | 59.9 ms | 141.5 ms | 138.7 ms | 90.2 / 90.8 MB | 0.00 / 0.00% |
| 0.4.20 | 17,692,672 | 62.0 ms | 144.5 ms | 145.7 ms | 90.6 / 90.7 MB | 0.00 / 0.00% |
| 0.4.21 | 11,369,472 | 62.1 ms | noisy (220.5 / 329.2 / 300.4) | noisy (150.0 / 154.0 / 472.6) | 90.4 / 91.0 MB | 0.00 / 0.00% |

Measured 2026-12-31 with `tools/bench.ps1`, five runs each, on the published
`Kaelis.exe` files from the GitHub Releases (CI MSVC builds). 0.4.21 was benched
three times: CLI medians 62.1, 62.9 and 62.2 ms (p95 101.5 / 96.0 / 94.8);
private 90.3–90.5 / 90.9–91.1 MB; 402–414 handles; idle 0.00 % on every run;
working set 14.4–15.9 / 15.0–16.5 MB. Its three runs gave empty-window medians
220.5 / 329.2 / 300.4 ms and 200-jar medians 150.0 / 154.0 / 472.6 ms, with
clean samples at 141.5–157.6 ms (same as 0.4.19's 141.5 ms and 0.4.20's
144.5 ms) and contended samples at 300–622 ms, because another cargo build ran
on the host; the medians are not comparable and no startup change is claimed. The
real 0.4.21 result is size: −6,323,200 B (−35.7 %) vs 0.4.20 and −5,824,512 B
(−33.9 %) vs 0.4.19; setup, DMG, macOS ZIP, deb, AppImage and tar.gz also drop
24–34 %.

0.4.14 and 0.4.15 were measured on 2026-12-11 with five runs each, same host
and fixtures. 0.4.15's local release binary was 16,638,464 B. The published Rust
1.89 EXE is 17,182,208 B, 39,936 B larger than 0.4.14; no size claim is made. Its
empty-window samples were 419, 169, 156, 159 and 157 ms: the first run is cold,
the rest warm. The 0.4.14 median was 422 ms, so the cold run matches the control
and no speedup is claimed. The 200-jar case stayed at 152–160 ms. Private
memory and idle CPU are flat. Do not put the 16.63 MB local size beside the
1.89.0 release assets as if they were the same build.

0.4.9 and 0.4.10 were flat within run-to-run noise. 0.4.11 did not improve
startup, memory or idle CPU; its published run was slower on startup. One empty
sample was 1,299 ms and earlier runs also varied; the interleaved audit below
later showed that reading was noise, not a regression. The real 0.4.11 win is
binary size: 17,088,000 B, 66,048 B below 0.4.10.

## Interleaved startup audit (0.4.13)

Third dataset, also separate: nine runs, rotated and interleaved in one session
on one Windows x64 host, one fixture, median and p95.

| Build | Median | p95 |
|---|---:|---:|
| 0.4.10 | 568.6 ms | 692.6 ms |
| 0.4.11 | 508.3 ms | 691.9 ms |
| 0.4.12 | 498.7 ms | 686.7 ms |

Rotating the builds inside one session removed the ordering and cache effects
that produced the earlier 733 ms empty sample. Result: **the newer builds are
not slower**, and there is no speedup to claim either. Do not put these rows in
the `bench-lite` or `tools/bench.ps1` tables, and do not describe them as a win.
No interleaved measurement exists for 0.4.13 or later; use the
`tools/bench.ps1` table above for 0.4.14 and 0.4.15.

## Rules

- Bars start at zero.
- Print the value at the bar end; do not rely on colour.
- Direct labels over a legend where possible.
- Provide a data table fallback.
- Never call a flat result a speedup.
- Re-measure after any release binary changes; keep both builds under different
  filenames so the older-build sweeper cannot delete the baseline.

## Links

- [[Kaelis Web System]]
- [[Kaelis Current State]]
- [[Kaelis Roadmap]]
