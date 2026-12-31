# Kaelis · agent contract

Read [docs/brain/Kaelis Brain.md](docs/brain/Kaelis%20Brain.md) before non-trivial work.
It is the shared source of truth for humans and agents; sync it to Obsidian with
`tools/sync-brain.ps1`.

## What this is

Kaelis is a proprietary, native Rust Minecraft launcher for Windows, macOS and
Linux. Instances, content, accounts and the library live in one immediate-mode
window. No telemetry, no background daemon, no admin rights, no third-party
requests on the product page.

## Invariants

- Native first. Hot paths stay in Rust; the launcher is event-driven when idle.
- One version: `[workspace.package].version` in `Cargo.toml`. Never duplicate it
  in a crate manifest.
- No unmeasured claims. Benchmark numbers must name the host, harness, fixture,
  run count and median. Never compare rows from different harnesses.
- No hidden state, telemetry endpoint, cookie or third-party page request.
- No source leaks into `site/`, release assets or public artifacts.
- Preserve the licence: proprietary freeware, not open source.
- Web: one inline document; rounded radius tokens; scene-image hero; no fixed
  background layer or third-party request; lazy previews; reduced-motion
  fallbacks.

## Local commands

```bash
cargo fmt --all --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release -p kaelis-launcher
powershell -NoProfile -File tools/serve-site.ps1 -Port 8088
```

Run the local commands above before a push when this host has a working Rust
linker. CI is the independent compile/test gate and the only source of
published binaries; release builds pin Rust 1.100.1. A host with only `rustfmt`
still gets a syntax check from `cargo fmt --all --check`.

## Standing sync rule

When a change is done: bump the version when launcher code changed, update
README, CHANGELOG and this brain, run the checks, commit and push, wait for CI,
tag and release, verify the live page and checksums, then mirror the full
source to the private backup repository `fuvji/kaelis-backup`. Do not leave a
finished change uncommitted, undocumented or unbacked up.

## Release contract

1. Bump the workspace version (current line: `0.4.x`).
2. Add `## What's new in <version>` to `README.md`; release notes are lifted from
   that exact heading.
3. Add a `CHANGELOG.md` section.
4. Run formatting; push; wait for CI green.
5. Tag `v<version>` and push the tag. Never move a published tag.
6. Verify the release checksum, Pages hydration and live links.
7. Update the brain's [Current State](docs/brain/Kaelis%20Current%20State.md) note.

## Change discipline

- Make the smallest change that fully solves the request.
- Update the brain when architecture, commands, versions, benchmarks or release
  state change.
- Prefer measured results over optimistic copy. Flat results are labelled flat.
- Inspect the final diff and test the affected surface before finishing.
