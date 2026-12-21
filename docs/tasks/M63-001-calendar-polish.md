---
id: M63-001
title: Calendar polish and the missing basics
phase: M63
status: doing
depends_on: []
branch: task/M63-001-calendar-polish
---

## Goal

The Calendar reads as one consistent surface and covers what a person expects of a
calendar: an event can span days (an all-day trip, a week of exams), a day or a date can
be reached in one gesture, and the grid, Day panel and form use the app's own icons,
tokens and empty-state anatomy.

## Context

- The user asked (2026-12-20) to study the Calendar, make its visuals consistent and
  find any missing key feature. Study findings (Xephyr, month and week, form):
  - The form cannot create a multi-day event (only a time-of-day End); imported ones
    show but cannot be made or changed in length.
  - Month cells: day number right-aligned while the weekday header is centred and the
    Week view is left-aligned; today is only an accent number; events of other months
    look as strong as the month's own; `↻` and `↳` are Unicode glyphs (AGENTS: Lucide
    icons only); all-day and multi-day events look like timed text.
  - The Day panel empty state is a bare 14px line with no hint and no next action
    (DESIGN's state table asks for label, hint and one action).
  - No way to jump to a date except paging; no double-click to add an event; buttons
    carry no key hints.
- [DESIGN.md](../DESIGN.md) Calendar bullet and state table; D-0047 (shared date
  input), D-0055 (viewer clock), D-0018 (editing keeps unknown properties).

## Scope

In:

- `app-calendar`: `EventFields.end_date`, written as an exclusive `DTEND;VALUE=DATE` for
  an all-day event and a `DTEND` datetime for a timed one; kept on update.
- `app-ui`: End date field in the form; click on the title opens the date picker to
  jump; double-click a day adds an event there; key hints in tooltips; today chip,
  left-aligned numbers, dimmed other-month events, Lucide repeat/continuation icons,
  band for all-day and multi-day events; Day panel empty state with `New event`.

Out (filed as follow-ups):

- A time-grid Week view, drag to move or resize, colour per category, repeat end
  (`UNTIL`/interval), editing one occurrence, calendar search.

## Acceptance criteria

- [ ] A new all-day event with an End date saves, shows on every covered day in Month,
      Week and the Day panel, and reloads into the form with the same End date.
- [ ] A timed event with an End date on another day saves and reloads the same.
- [ ] An end date before the start is refused with one sentence.
- [ ] Editing an imported multi-day event without touching End keeps its span.
- [ ] Title click opens the date picker; choosing a day selects it (and moves the grid).
- [ ] Double-clicking a day opens New event on that day.
- [ ] Grid uses no Unicode glyph markers; today, other-month and all-day states follow
      DESIGN's tokens.
- [ ] Empty Day panel shows label, hint and a `New event` action.
- [ ] `proptest` covers the end-date write/read round trip.
- [ ] Xephyr evidence recorded, DESIGN.md updated.
- [ ] `nix develop -c ./scripts/check.sh` passes.

## Verification

```
nix develop -c cargo test -p app-calendar
nix develop -c cargo test -p app-ui calendar
nix develop -c ./scripts/check.sh
scripts/ui.sh up   # Month, Week, form, Day panel, date jump
```

## Log

- 2026-12-20 agent: task written; worktree `../codename-sic-cal` (the main tree holds
  the user's uncommitted top-bar edits, which this task does not touch).

## Result

Filled when done.
