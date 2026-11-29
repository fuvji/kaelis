---
type: reference
summary: Measured post-0.4.14 candidates, maintenance and deferred Kaelis work.
project: Kaelis
created: 2026-11-10
last_touched: 2026-11-29
title: Kaelis Roadmap
tags:
  - kaelis
  - roadmap
status: active
updated: 2026-11-29
---

# Kaelis Roadmap

## After 0.4.14

0.4.14 is a feature release: saving a new Minecraft version or loader on an
instance re-resolves its mods, resource packs and shader packs for that target,
swaps in hash-verified replacements and disables the rest. The shell also asks
DWM for the acrylic material and rounds one notch further. It makes no speed
claim; the Windows EXE is 17,142,272 B, 43,520 B above 0.4.13. The startup
question from 0.4.11 stays closed: nine rotated, interleaved runs measured
568.6 / 508.3 / 498.7 ms median (0.4.10 / 0.4.11 / 0.4.12) with p95 of
692.6 / 691.9 / 686.7 ms.

1. **Look at the acrylic shell.** The DWM backdrop request, the 90 % panel fill
   and the 11/14/17/18 px radii compile and are CI-green, but nobody has seen
   the window since they landed. Capture Windows 11 first, then Windows 10 to
   confirm the material falls back cleanly.
2. **Exercise a real switch.** Move a test instance with roughly 40 mods and a
   shader pack from 1.20.1 Fabric to 1.21.4 NeoForge, and record replaced,
   current and disabled counts, the elapsed time, and that the first launch
   reaches the title screen. The six unit tests cover the planning rules, not
   live Modrinth answers.
3. **Windows 10 corner check.** The `SetWindowRgn` fallback is compiled and
   CI-green; confirm it on a real Windows 10 desktop — resize, maximize and
   restore — and record the capture beside the 0.4.12 Windows 11 evidence.
4. **Loader setup evidence.** Re-run the ignored clean-root network test against
   the 0.4.13 chain (no Java, empty Forge 1.20.1 root) on a host with a
   toolchain, and record the elapsed time and the runtime it installed.
5. **First-frame work.** Verify the older-build sweep and the settings read stay
   off the paint path; instrument rather than guess.
6. **Next binary reduction.** The TLS removal proved the approach; the new
   switch module added 43,520 B. Find the next real reduction and record exact
   bytes against the 0.4.14 assets.
7. **Benchmark 0.4.14.** It has no measurement yet. If one is taken, use
   `tools/bench.ps1`, three runs, same host and fixture, and keep it out of the
   interleaved table.

Acceptance: a change with a repeatable improvement beyond host noise, or an
honest "no change" and no version bump for performance alone.

## Maintenance

- Keep compatible dependency patches current; CI is the compile gate on this
  host, which has no Rust toolchain at all.
- Review the six open Dependabot PRs (actions group, `zip`, `tray-icon`, `sha1`,
  `rfd`, `base64`); they are major bumps and need a read, not a rubber stamp.
  All six heads were green as of 2026-11-29: `base64` 0.23.1 (#6) needed only a
  rebase onto `main`, and `zip` 9.8.2 (#2) needed the fallible-name migration
  in `kaelis-api`, which sits on its branch. 0.4.14 shipped without them.
- Regenerate previews from the tagged binary, never from a stale build.
- Run accessibility/Lighthouse review on the benchmark lab and hero.
- Add a check that every screenshot status bar matches the release version.
- Keep `site/downloads` metadata synchronized with the latest release. Pages
  hydrate from `releases/latest`, so the committed sheet has to match the tag;
  the 2026-11-29 pass fixed a stale sheet and fourteen stale page slots.

## Deferred

- More chart views only if they answer a real question; no decorative dashboards.
- Custom domain and email; not needed for product correctness.
- Auto-update channel for macOS/Linux; archives are deliberate today.

## Links

- [[Kaelis Benchmark Protocol]]
- [[Kaelis Current State]]
- [[Kaelis Decisions]]
