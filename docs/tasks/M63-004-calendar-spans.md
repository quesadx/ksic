---
id: M63-004
title: Calendar span bars, measured cells and theme-safe fills
phase: M63
status: done
depends_on: [M63-001]
branch: task/M63-004-calendar-spans
---

## Goal

Multi-day and all-day events look like one clean, consistent thing next to single-day
events, in every theme and window size; the limits M63-001 left (an estimated cell
height, unchecked light theme and small window) are closed.

## Context

- User feedback (2026-12-20): multi-day events had no consistent style against the app
  design or single-day events; limits to fix; small windows must be perfect; custom
  themes must not look wrong or use fixed colours; the selected (darker) day must not dull
  a bar's colour.
- [M63-001](M63-001-calendar-polish.md) (bands, end dates), [DESIGN.md](../DESIGN.md)
  Calendar bullet.

## Scope

In: `calendar_view::week_slots` (one lane per span per week), `calendar_slot` bars
and lines for Month and Week, measured month rows, compact cells, narrow columns,
`theme::{accent_wash, on_accent}`, DESIGN. Out: M63-002, M63-003.

## Acceptance criteria

- [x] A span keeps one lane across its week row, runs flush through cell padding, has a
      `MARK` accent edge where it starts and its title on its first day in the row.
- [x] Month and Week draw the same bars; the Week strip does not scroll.
- [x] Cells list what their measured height holds; cells too short for a line and
      `+n more` show a count; the Day panel lists everything.
- [x] Narrow columns keep titles readable (no icon; Week stacks the time).
- [x] The wash is opaque, so selected/today cells do not tint it, and only as strong as
      every bundled theme's text allows (test over all 375 themes); today's date uses
      `on_accent`.
- [x] Light theme and 800x600 checked in Xephyr; graph updated; `check.sh` passes.

## Log

- 2026-12-20 agent: lane model first (pure, tested), then one renderer for bars, gaps
  and lines. The estimated line count became a `canvas` prepaint measurement of a week
  row (the Garden's pattern), with the window estimate only for the first frame.
- 2026-12-20 agent: Xephyr: dark 1920x1080 month and week with overlapping spans (one
  crossing a week, one timed multi-day); 800x600 month (compact counts) and week
  (stacked times); light theme month; selected-day bar colour. The bundled-theme test
  found two themes (Oslo, Tokyo Night Terminal Storm) whose text fell under 4.5:1 on a
  fixed 16% wash: the wash now steps down per theme.
- 2026-12-20 agent: `open_calendar` in tests resizes to 1400x1000 (the default 800x600
  window is genuinely compact); tests of small layouts resize themselves.

## Result

Done. Not done: a bar's title is clipped to its first cell (long titles on a one-day
column ellipsise); drag to move or resize; a custom theme with an accent close to its
page colour gets a faint wash (the edge stays; at most 8 bundled themes, held by a test).
