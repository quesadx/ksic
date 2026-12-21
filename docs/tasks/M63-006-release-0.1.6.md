---
id: M63-006
title: Release 0.1.6-preview, the calendar release
phase: M63
status: doing
depends_on: [M63-001, M63-004, M63-005]
branch: task/M63-006-release-0.1.6
---

## Goal

Publish 0.1.6-preview: the Calendar polish (multi-day events, date jump, span bars, small
windows and every theme), the menu strip that stays out until its X, and the Garden wind
floor, marked Latest, with the budgets re-measured.

## Scope

In: version bump (workspace crates, `flake.nix`, `Cargo.lock` workspace lines only),
`docs/RELEASE.md`, `docs/PRODUCT.md`, README screenshots the Calendar changed, `scripts/budget.sh all`
on the release build, the PLAN history row.
Out: any app change, new decisions, pin changes. The 50,000-scale release
([M62-002](M62-002-release-0.1.6-big-scale.md)) moves to 0.1.7-preview.

## Acceptance

- [ ] `scripts/budget.sh all` is green on a build of this branch; the output is in PERFORMANCE.md Run 31.
- [ ] README screenshots of the Calendar are refreshed.
- [ ] `./scripts/check.sh` green.
- [ ] Merged, pushed, tagged `v0.1.6-preview`; the release workflow attaches the Flatpak and the release is Latest.

## Log

- 2026-12-20 agent: branch `task/M63-006-release-0.1.6`; version bumped in 8 manifests, `flake.nix`
  and the 8 workspace lines of `Cargo.lock` (no pin changed), `docs/PRODUCT.md`.

## Result

Filled when done.
