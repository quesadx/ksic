---
id: M63-002
title: Repeat end and interval for events
phase: M63
status: todo
depends_on: [M63-001]
branch: ""
---

## Goal

A repeating event can end ("until a date" or "after N times") and repeat every N days, weeks, months or years, from the form. Today a series either runs forever or reads as Custom and cannot be changed, so a weekly lecture cannot stop at the end of term.

## Context

Found while studying the Calendar in [M63-001](M63-001-calendar-polish.md).

## Scope

In:

- `app-calendar`: `set_repeat` takes an interval and an end; `UNTIL` matches DTSTART's value type (date, floating, UTC for zoned starts); decode reads them back so the form shows them instead of `Custom`.
- `app-ui`: Repeat gets "Every" and "Ends" (never, on a date, after N) in the form.

Out:

- Anything else on the Calendar backlog (drag to move, colour per category, editing one
  occurrence, search).

## Acceptance criteria

- [ ] A weekly event with an end date saves, reloads into the form and stops on that day (all-day, floating, UTC and TZID starts).
- [ ] Every 2 weeks round-trips.
- [ ] A rule the form cannot express (BYDAY, BYSETPOS) still reads as Custom and is never rewritten by an untouched form.
- [ ] `proptest` covers rule write/read.
- [ ] `./scripts/check.sh` passes.

## Verification

Tests first (`proptest` for recurrence), then Xephyr evidence.

## Log

- 2026-12-20 agent: filed from M63-001.

## Result

Filled when done.
