---
id: M63-001
title: Calendar polish and the missing basics
phase: M63
status: done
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

- [x] A new all-day event with an End date saves, shows on every covered day in Month,
      Week and the Day panel, and reloads into the form with the same End date.
- [x] A timed event with an End date on another day saves and reloads the same.
- [x] An end date before the start is refused with one sentence.
- [x] Editing an imported multi-day event without touching End keeps its span.
- [x] Title click opens the date picker; choosing a day selects it (and moves the grid).
- [x] Double-clicking a day opens New event on that day.
- [x] Grid uses no Unicode glyph markers; today, other-month and all-day states follow
      DESIGN's tokens.
- [x] Empty Day panel shows label, hint and a `New event` action.
- [x] `proptest` covers the end-date write/read round trip.
- [x] Xephyr evidence recorded, DESIGN.md updated.
- [x] `nix develop -c ./scripts/check.sh` passes.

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

- 2026-12-20 agent: `app-calendar`: `EventFields.end_date` (all-day: exclusive `DTEND;VALUE=DATE`;
  timed: `DTEND` on that day, end time required; before the start is an error; `None`
  keeps and shifts the stored end). Unit tests for create, shorten, timed, refusal and an
  untouched edit, plus a `proptest` that the written span reads back after create and edit.
- 2026-12-20 agent: `app-ui`: form pairs Date/End date and Time/End time; moving the start
  moves the end date; the picker refuses an end before the start; title button and `G`
  open the date jump; double-click a day opens an unsaved New event; tooltips carry keys;
  today is a filled accent square; day numbers and weekday heads are left-aligned; other
  months' events are muted; `↻` and `↳` are gone (Lucide `repeat.svg`, words in labels);
  all-day and multi-day events sit on `theme::accent_wash`; a month cell lists as many
  lines as the window holds (4 to 9); the empty Day panel has a hint and `New event`.
- 2026-12-20 agent: tests: 570 app-ui tests pass (6 new: span round trip and shorten,
  end follows start and is refused before it, timed span needs an end time, title and `G`
  jump, double-click, tall-vs-short cell lines, empty-day action); `./scripts/check.sh`
  green.
- 2026-12-20 agent: Xephyr (`scripts/ui.sh`, 1920x1080, scratch example vault): Month and
  Week before and after, the form with End date, the End date picker (opens on the start),
  a saved 4-day span showing as bands on each covered day, `G` opening "Go to date", a
  click on another month's day moving the grid. Not run: Week at the minimum window and
  high zoom (layout tests cover the form there), a light theme.

## Result

Done: end date (multi-day events can be made, edited and shortened in the form), date jump
(title and `G`), double-click to add, repeat and continuation as icons and words, today
square, left-aligned numbers, muted other-month events, bands for all-day and multi-day
events, height-aware month cells, empty Day panel with an action, key hints in tooltips.
Files stay the source of truth; nothing is saved by a click or double-click without Save.
Left out and filed: [M63-002](M63-002-repeat-end-and-interval.md) (repeat until / every N)
and [M63-003](M63-003-week-time-grid.md) (a time-grid Week view). Backlog items still
open: drag to move, colour per category, editing one occurrence, calendar search.
Shortcut: the month cell line count is estimated from the window height, not measured.
