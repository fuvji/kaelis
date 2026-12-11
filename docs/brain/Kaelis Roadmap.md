---
type: reference
summary: Measured post-0.4.15 candidates, maintenance and deferred Kaelis work.
project: Kaelis
created: 2026-11-10
last_touched: 2026-12-11
title: Kaelis Roadmap
tags:
  - kaelis
  - roadmap
status: active
updated: 2026-12-11
---

# Kaelis Roadmap

## After 0.4.15

0.4.15 is a latency and cleanup release. The Content browser asks Modrinth and
CurseForge in separate tasks, paints the first answer and merges the second; a
provider that misses six seconds is reported while the other stays usable. A
completed instance scan is cached for the session, snapshots default to off and
the instance editor's Minecraft field is a combo box over the Mojang manifest.
The 0.4.14 acrylic request was removed: the opaque shell hid it, so it was only
compositor work. No speed claim is made until `tools/bench.ps1` reports one.

1. **Benchmark 0.4.15.** Done on 2026-12-11 with five runs: 60 ms CLI, 159 ms
   warm empty (419 ms cold), 158 ms with 200 jars, 90.5/91.1 MB private, 0.00 %
   idle. The 0.4.14 control was 62/422/539 ms and 91.1/91.8 MB. Keep the
   `tools/bench.ps1` rows separate from the older `bench-lite` and interleaved
   startup datasets, and do not claim a speedup: the cold run matches 0.4.14.
2. **Second-search check.** The streaming path now resets its received mask on
   every new search. Confirm in the running app that a second query replaces
   the first page and that a late answer from the first query cannot merge.
3. **Exercise a real switch.** Move a test instance with roughly 40 mods and a
   shader pack from 1.20.1 Fabric to 1.21.4 NeoForge, and record replaced,
   current and disabled counts, the elapsed time, and that the first launch
   reaches the title screen. The unit tests cover the planning rules, not live
   Modrinth answers.
4. **Windows 10 corner check.** The `SetWindowRgn` fallback is compiled and
   CI-green; confirm it on a real Windows 10 desktop — resize, maximize and
   restore.
5. **Loader setup evidence.** Re-run the ignored clean-root network test against
   the ordered setup chain (no Java, empty Forge 1.20.1 root) on a host with a
   toolchain, and record the elapsed time and the runtime it installed.
6. **First-frame work.** Verify the older-build sweep and the settings read stay
   off the paint path; instrument rather than guess.
7. **Next binary reduction.** `libc` is Unix-only now, so the Windows graph no
   longer links it. Find the next real reduction and record exact bytes against
   the 0.4.15 assets.

Acceptance: a change with a repeatable improvement beyond host noise, or an
honest "no change" and no version bump for performance alone.

## Maintenance

- Keep compatible dependency patches current. The local MSVC toolchain and
  GitHub CI are both compile gates now.
- Review the six open Dependabot PRs (actions group, `zip`, `tray-icon`, `sha1`,
  `rfd`, `base64`); they are major bumps and need a read, not a rubber stamp.
  All six heads were green as of 2026-11-29: `base64` 0.23.1 (#6) needed only a
  rebase onto `main`, and `zip` 9.8.2 (#2) needed the fallible-name migration
  in `kaelis-api`, which sits on its branch. 0.4.15 shipped without them.
- Regenerate previews from the tagged binary, never from a stale build.
- Run an accessibility/Lighthouse review on the benchmark lab and hero.
- Add a check that every screenshot status bar matches the release version.
- Keep `site/downloads` metadata synchronized with the latest release. Pages
  hydrate from `releases/latest`, so the committed sheet has to match the tag.

## Deferred

- More chart views only if they answer a real question; no decorative dashboards.
- Custom domain and email; not needed for product correctness.
- Auto-update channel for macOS/Linux; archives are deliberate today.

## Links

- [[Kaelis Benchmark Protocol]]
- [[Kaelis Current State]]
- [[Kaelis Decisions]]
