---
id: M63-006
title: Release 0.1.6-preview, the calendar release
phase: M63
status: done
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

- [x] `scripts/budget.sh all` is green on a build of this branch; the output is in PERFORMANCE.md Run 31.
- [x] README screenshots of the Calendar are refreshed.
- [x] `./scripts/check.sh` green.
- [x] Merged, pushed, tagged `v0.1.6-preview`; the release workflow attaches the Flatpak and the release is Latest.

## Log

- 2026-12-20 agent: branch `task/M63-006-release-0.1.6`; version bumped in 8 manifests, `flake.nix`
  and the 8 workspace lines of `Cargo.lock` (no pin changed), `docs/PRODUCT.md`.
- 2026-12-20 agent: `main` was brought up first: M63-001/-004 (Calendar) and M63-005 (the user's top-bar edits, committed unchanged as their
  own task and rebased) fast-forwarded and pushed after a green `check.sh` on the combined tree.
- 2026-12-20 agent: `scripts/screenshots.sh`: all scenes regenerated; the event scene's Tab count and zoom updated for the new form
  (End date adds one tab stop; one `ctrl+minus` so the longer form fits without scrolling). Home, math and Garden shots changed only
  in the date they show.
- 2026-12-20 `scripts/budget.sh all 5` (Run 31): 37 ms, 9.3 MB, 50 ms, 6 /s, 57.47 MB; every budget met, nothing moved.
- 2026-12-20 agent: M62-003 (wind floor, `doing` with one open box) closed by reference (its log says why a direct measurement was
  dropped). M62-002 retitled 0.1.7-preview.

## Result

0.1.6-preview: the Calendar release. Release note in `docs/RELEASE.md`; Run 31 in PERFORMANCE.md; README numbers unchanged (nothing moved).
Tagged `v0.1.6-preview`; the release workflow builds and attaches the Flatpak and marks it Latest.
