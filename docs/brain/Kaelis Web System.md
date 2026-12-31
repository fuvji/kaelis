---
type: reference
summary: Kaelis product page layout, scene gallery, preview dialog, motion and benchmark lab.
project: Kaelis
created: 2026-11-10
last_touched: 2026-12-31
title: Kaelis Web System
tags:
  - kaelis
  - web
  - design
status: active
updated: 2026-12-31
---

# Kaelis Web System

One inline HTML document in `site/index.html`. No framework, webfont, analytics,
cookie or third-party request. The download picker is local JavaScript; every
artifact row is a direct link when scripting is off.

## 0.4.21 structure

0.4.21 is a size-release bump: the page markup, copy and assets stay as in
0.4.20. Only the version strings (`softwareVersion`, footer `Kaelis · v0.4.21`,
`llms.txt`), the hydrated download sizes and hashes, and the benchmark notes
in the brain change. The mark check passes unchanged.

## 0.4.20 structure

0.4.20 is a dependency-release bump: the page markup, copy and assets stay as
in 0.4.19. Only the version strings (`softwareVersion`, footer `Kaelis · v0.4.20`,
`llms.txt`), the `sitemap.xml` `lastmod` (2026-12-31) and the hydrated
download sizes and hashes change. The header, footer, icons and app keep the
14-facet aurora crystal; the mark check still passes unchanged.

## 0.4.19 structure

The 0.4.19 page keeps the 0.4.18 structure with the 14-facet aurora crystal mark
(header and footer inline SVG, favicon, PWA icons, touch icon, social card), fresh app
captures from the 0.4.19 build (status bar `Kaelis 0.4.19`) and the rebuilt
26 s film with poster and captions. Copy names Above normal game priority.
`tools/check-mark.ps1` (CI "Site assets" job) compares the polygons in the
standalone SVG and both inline SVGs with `mark.rs` and the asset generator, so
the header, footer, icon and app cannot drift apart.

- Sticky blurred header: crystal mark + wordmark, section links, GitHub icon
  button, Download pill. Below 760 px the links swap to one native `<details>`
  menu; no custom focus trap.
- Full-bleed hero: `assets/scene-hero.jpg` under a two-stop shade, one pill,
  `Minecraft, at full speed.`, one-sentence lede, three actions (Download,
  Windows setup, film) and a four-cell glass stats strip (297 ms, 18.9 MB,
  0.00 %, 0 telemetry — the 0.4.6 bench-lite run).
- Showcase: the Overview capture in a rounded frame with a glow, then six
  chips (instances, mods, resource packs, shaders, modpacks, accounts).
- Features: two split cards (launch, in-game) with `scene-castle.jpg` and
  `scene-trial.jpg`, then ten compact feature cards.
- Benchmarks: four stat cards, the benchmark lab, the data table and the note.
- Gallery: six real Minecraft in-game screenshots (16:9, 1200×675, from
  minecraft.net) in a three-column grid, credited below the grid, then the
  seven 1080×700 app captures in a four-column grid. All thirteen are lightbox
  triggers in DOM order.
- Film (poster + lazy MP4), developer card (avatar `assets/fuvji.jpg`,
  `fuvji · epufk`, GitHub links, Discord card), downloads, automation, support,
  FAQ, footer.
- No fixed background blobs, vault graph or grain layer. Real Minecraft
  screenshots carry the colour; no generated scene art is used.

## Shape scale

| Token | Value | Use |
|---|---:|---|
| `--r-sm` | 12 px | skip link, menu rows |
| `--r-md` | 18 px | cards, commands, disclosures, stats |
| `--r-lg` | 26 px | hero stats, showcase frame, film, bench |
| pill | 999 px | buttons, chips, picker controls |

## Surfaces and tokens

- Base `#07080b`; panels `#0d1016` and `#11151d`; lines are white at 8 % and
  16 %; text `#f5f6f4`, muted `#a4acb9`, dim `#7b8492`.
- Accent gradient `#c2d7ff → #7da7ff → #67dfca` for primary buttons, headline
  emphasis and the bench "new" bar. macOS picker accent is violet `#c4b5fd`,
  Linux is mint `#65dfca`.
- Display type is Bahnschrift / Avenir Next / Segoe UI Variable Display; body is
  the system UI stack; metadata is the monospace stack. No web fonts.

## Smart downloads

- The picker detects Windows, macOS or Linux from `userAgentData` / `platform`
  and offers the native artifact. iPadOS (touch-capable `MacIntel`) and Linux
  ARM are not mapped to the x64-only Linux packages.
- Windows recommends the portable EXE with a secondary Setup link; macOS the
  universal DMG; Linux the AppImage. Every platform row remains below.
- Windows Setup stays discoverable: hero button, downloads header link and the
  installer row with accent background and `INSTALLER` chip.
- The artifact tile shows `EXE`, `DMG` or `APPIMAGE` through one CSS variable.
- Every `data-release` size/hash slot is unchanged, so `tools/hydrate-site.ps1`
  still finds exactly one of each. Fallbacks hold the previous release until the
  Pages deploy hydrates them.

## Preview viewer

- One native `<dialog>` capped at 1,180 px, opened by every `data-lightbox-src`
  trigger (13 in 0.4.18). Title and one-line meta change per slide; focus lands
  on the title.
- Left/right arrows, Escape, the close control and a pointer-safe backdrop click
  dismiss it. Focus returns to the originating card.
- The lightbox image keeps its natural aspect ratio (16:9 scenes, 1080:700 app
  captures) and is capped by viewport height.
- `scrollbar-gutter: stable` on the root keeps the modal-open scrollbar change
  from shifting the page.

## Benchmark lab

- Tabs: Memory / Startup / CLI.
- Three releases share one harness: 0.3.7, 0.4.5, 0.4.6.
- Zero-baseline horizontal bars, direct values, one shared scale per metric.
- Memory trend SVG + data table fallback.
- Delta colour is reserved for a real win; flat metrics use muted text and say
  "within run-to-run noise".
- Memory: 86.6 → 19.4 → 18.9 MB (−67.7 MB, −78%).
- Startup: 285.3 → 288.8 → 296.8 ms (flat/noise).
- CLI: 62.5 → 63.0 → 63.1 ms (flat/noise).

## Performance rules

- Scene hero and the crystal mark are the only preloaded assets; every gallery
  image, app capture, avatar and poster is lazy.
- Film has `preload="none"`; its poster is requested only when the film is
  within 300 px. The play control links to the MP4 before JavaScript.
- Below-fold sections use `content-visibility: auto`. The hero entrance is a
  one-shot CSS animation; reduced motion removes it.
- Hover motion is limited to small transform lifts and image scales. No scroll
  listener, reveal observer, animated blur or third-party embed.
- Mobile navigation is the same native `<details>` menu; Escape closes it.
- Static site can deploy at a project subpath or domain root.

## Links

- [[Kaelis Benchmark Protocol]]
- [[Kaelis Build And Release]]
- [[Kaelis Brain]]
