---
id: M63-003
title: Time-grid Week view
phase: M63
status: todo
depends_on: [M63-001]
branch: ""
---

## Goal

The Week view lays timed events on an hour axis (with an all-day strip and a now line) so a day reads as a schedule and overlaps are visible. Today each day is a plain list in a tall empty column.

## Context

Found while studying the Calendar in [M63-001](M63-001-calendar-polish.md).

## Scope

In:

- `app-ui`: 7 columns on an hour grid, an all-day strip above it, overlap columns, a now line for today, click an empty slot to start an event at that hour; scroll to the working hours on open.
- Reuse the existing pill, band and menu helpers; Month and the Day panel do not change.

Out:

- Anything else on the Calendar backlog (drag to move, colour per category, editing one
  occurrence, search).

## Acceptance criteria

- [ ] A timed event spans its start to its end on the grid; two overlapping ones sit side by side.
- [ ] Clicking an empty slot opens New event at that day and hour (unsaved until Save).
- [ ] Loading, empty and error states stay per DESIGN; keyboard navigation is unchanged.
- [ ] Layout tests at the minimum window and at high zoom.
- [ ] `./scripts/check.sh` passes.

## Verification

Tests first (`proptest` for recurrence), then Xephyr evidence.

## Log

- 2026-12-20 agent: filed from M63-001.

## Result

Filled when done.
