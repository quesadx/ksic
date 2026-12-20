---
id: M62-001
title: Release 0.1.5-preview, the performance campaign
phase: M62
status: done
depends_on: [M61-011]
branch: task/M62-001-release-0.1.5
---

## Goal

Publish 0.1.5-preview: everything M61 measured and fixed (start, memory, big notes, the first index, the calendar, the
Garden, drawings, the PDF viewer, the web bundle), marked Latest, with the budgets re-measured.

## Scope

In: version bump (workspace crates, `flake.nix`, `Cargo.lock` workspace lines only), `docs/RELEASE.md`, `docs/PRODUCT.md`,
README numbers that moved, `scripts/budget.sh all` on the release build, the PLAN history row.
Out: any app change, new decisions, pin changes, D-0074 (still `proposed`).

## Acceptance

- [x] `scripts/budget.sh all` is green on a build of this branch; the output is in PERFORMANCE.md Run 30.
- [x] README numbers match that run.
- [x] `./scripts/check.sh` green.
- [x] Merged, pushed, tagged `v0.1.5-preview`; the release workflow attaches the Flatpak and the release is Latest.

## Log

- 2026-12-20 agent: branch `task/M62-001-release-0.1.5`; version bumped in 8 manifests, `flake.nix` and the 8 workspace lines of `Cargo.lock`
  (no pin changed), `docs/PRODUCT.md`. The user's uncommitted example-vault edits are not part of the release.
- 2026-12-20 `scripts/budget.sh all 5` (Run 30): 37 ms, 9.3 MB, 50 ms, 6 /s, 57.4 MB; every budget met. It first read 69.4 MB, 40 ms, 9.5 MB and
  60 ms: the probe step's LTO-off settings leaked into the perf build. Fixed in `budget.sh` (per-command settings, `size` last) and rerun.
- 2026-12-20 `nix develop -c ./scripts/check.sh` passes.

## Result

0.1.5-preview: the M61 campaign as a release (start 61 -> 37 ms, idle 9.9 -> 9.3 MB, big notes, index, calendar, Garden, drawings,
PDF, web bundle -45%, `scripts/budget.sh`). README numbers unchanged (they already carried Run 24's); release note in
`docs/RELEASE.md`. Tagged `v0.1.5-preview`; the release workflow builds and attaches the Flatpak and marks it Latest.
