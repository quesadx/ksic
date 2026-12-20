---
id: M62-001
title: Release 0.1.5-preview, the performance campaign
phase: M62
status: doing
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

- [ ] `scripts/budget.sh all` is green on a build of this branch; the output is in PERFORMANCE.md Run 30.
- [ ] README numbers match that run.
- [ ] `./scripts/check.sh` green.
- [ ] Merged, pushed, tagged `v0.1.5-preview`; the release workflow attaches the Flatpak and the release is Latest.

## Log

## Result
