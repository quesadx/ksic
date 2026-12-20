---
id: M61-005
title: Calendar, reminders and every remaining small surface
phase: M61
status: done
depends_on: [M59-001]
branch: task/M61-005-calendar-and-small-surfaces
---

## Goal

The calendar and reminders, then Home, the math form, dialogs, settings and the theme picker. ULTRA, not tuning (see AGENTS.md "Main focus"): each part below is measured before
and after and held to a budget.

## How to run this task

One session, parts in the order below. Each part is finished (measured, optimised or
ruled out with its numbers) before the next starts. A part that runs long is not a reason
to hold the merge: record where it stopped and file the rest as a new `todo` task. If a
budget cannot be met in the current stack, measure a prototype and write a `proposed` ADR
for the user's sign-off instead of closing it.

## Parts

### 1. Calendar: grids, recurrence, ICS import and reminders (was M61-005)

Month and week grids with many events, expansion of recurring events (up to 1,000 occurrences a file), loading and importing large `.ics` collections, and the reminder timer.

**Context.** `app-calendar`, `calendar_view.rs`, `shell/calendar.rs`, `reminders.rs`; M18-001, M18-005. Recurrence needs `proptest` kept green.

**Work.**

- Build a fixture of thousands of events and many recurring series; measure load, expand and frame time; cache expansions per visible range. Keep every iCalendar property preserved.

### 2. Remaining surfaces: Home, math, dialogs, settings and themes (was M61-010)

Every surface not covered above: Home, the math form and gallery (`ratex`), dialogs and the date picker, the welcome guide, settings and keymap load, and the theme picker.

**Context.** M33, M36, M55-001, M56-001, `docs/DESIGN.md` state table. Each has to open without a visible frame drop.

**Work.**

- A one-line measurement per surface (open and first interaction) in a table; fix any over a frame (16.7 ms at 60 Hz) and record the rest as within budget.

## Common scope

In:

- Measure first with the PERFORMANCE.md method (release build, median of 5, host and versions noted) and the harness from [M59-001](M59-001-head-to-head-performance.md); record the starting numbers.
- Set a budget per metric: beat today's number by a stated margin, or give the reason it cannot be (no competitor benchmarks, M59-001).
- Optimise one change at a time, re-measuring each; keep only what the numbers support.
- A new PERFORMANCE.md run per part (and the README table if a headline moves).

Out: Features, behaviour, data formats and the non-negotiables do not change: no `unsafe`, atomic writes, `app_core::fs` only, wasm-safe paths, no new dependency without a reason, no pin or vendored-crate change without its decision record and `PATCH.md`.

## Acceptance criteria

- [x] For every part: before and after numbers in a PERFORMANCE.md run (host, versions, median of 5): Run 27
      (part 1 before and after on a worktree of the start commit; part 2 had no change to compare, so one table).
- [x] Every metric meets its budget, or the log says what was tried and why no more is possible. Part 1: load,
      poll, heap and frames beat today's number by 4x to 65x; the two frames that stay at a frame or more are a day
      with 170 events (17 ms month, 48 ms week) and the 5,500-file load (200 ms, background): both filed with the
      cause. Part 2: every surface is inside 16.7 ms, so nothing to fix. No ADR was needed (no stack change).
- [x] No other surface regresses beyond noise; start, idle `RssAnon`, idle CPU and wake-ups are re-checked
      (A/B of `main` against this branch, fat LTO: 9.3 MB, 6 wake-ups a second, start within the 7 ms host noise).
- [x] Unfinished or newly found slow cases each have their own `todo` task: M61-024, M61-025, M61-026, M61-027.
- [x] `./scripts/check.sh` passes.

## Verification

```
scripts/perf.sh 5
nix develop -c ./scripts/check.sh
```

## Log

- 2026-12-19 agent: started on `task/M61-005-calendar-and-small-surfaces`. Baselines first: two ignored probes in
  `app-ui/src/shell/tests/calendar_perf.rs` (a vdir of one-day events and series, and one big `.ics`), run on a
  worktree of the start commit with the probe files copied in (a cold build, 12 minutes). `perf` is blocked
  (`perf_event_paranoid=2`), so timing marks around each stage.
- 2026-12-19 agent: part 1. The baseline said it at once: `occurrences()` expanded every open-ended series to
  calcard's 10,000 cap (a yearly rule to the year 9999) and the load and the 30-second reminder poll both paid
  for it: 276 ms of CPU every 30 s at 330 files, 4.6 s at 5,500, and 5.5 MB / 71.5 MB of heap after a load.
  calcard has no range API, so `occurrences_until` sets an `UNTIL` on an in-memory copy. Tested against the
  unbounded list for nine rule shapes. Then the per-event strings (`Arc<ItemEvent>`), the per-frame whole-set
  answers (cached) and a binary-searched `events_on` / `next_per_event`.
- 2026-12-19 agent: import is disk-bound (a temp file, `fsync`, link and directory `fsync` per resource, a Python
  probe of the same sequence: 1.2-1.9 ms a file + 0.7 ms directory), so only its UI-thread blocking is a
  finding: M61-024. Nothing to change in the write path.
- 2026-12-19 agent: part 2. `surfaces_perf.rs`: every surface opens and takes its first interaction inside a frame;
  a key press in the headless harness costs 3.9 ms by itself, so the probe sets state instead of pressing keys,
  and checks the surface is on screen (the first math row had not opened; caught by that check). The theme
  picker reads 9.3 ms against Run 21's 5 ms, identical on `main`: M61-027.

- 2026-12-19 agent: A/B with `scripts/perf.sh` (new `PERF_CALENDAR=330`): a 330-file calendar made `main` hold 17.4 / 18.2 MB
  and burn 920 ms of CPU in the first 6 s (the load and the reminder poll both expanding at start); the branch
  10.3 MB and 70 ms. No-calendar vault unchanged. `shrink_to_fit` on the items: no gain, reverted. `check.sh`
  first failed on `is_multiple_of` in the probe; fixed. `/graphify . --update` is a skill flow with no CLI in
  this session, so the graph was not refreshed for the doc edits.

## Result

**Done.** PERFORMANCE.md Run 27 (parts 1 and 2 and the idle re-check), RAM.md Run 19.

| Metric | Before | After | Change |
|---|---:|---:|---:|
| Calendar load, 330 / 5,500 files (background thread) | 277 ms / 4.74 s | 10.2 / 200 ms | -96% / -96% |
| Reminder poll every 30 s, 330 / 5,500 files | 276 ms / 4.57 s | 4.0 / 69 ms | -99% / -98% |
| Heap after the first load, 330 / 5,500 files | +5.5 / +71.5 MB | +0.8 / +13.7 MB | -85% / -81% |
| In the app, vault with 330-file calendar: RssAnon / CPU first 6 s | 17.4-18.2 MB / 920 ms | 10.3 MB / 70 ms | -42% / -92% |
| Month frame, 330 / 5,500 files (empty month 1.26 ms) | 6.85 / 111.6 ms | 3.74 / 17.1 ms | -45% / -85% |
| Per-frame `event_count` + `categories`, 5,500 files | 68 ms | 0.04 us | gone |
| Small surfaces (14 rows) | 1.1-10.4 ms | unchanged | all inside a frame |
| Start / RssAnon / wake-ups, 5-note vault (A/B) | 44-45 ms / 9.3 MB / 6 | 38-46 ms / 9.3 MB / 6 | noise |

Files: `app-calendar/src/lib.rs` (`occurrences_until`, one-copy isolation, three tests), `app-ui/src/calendar_view.rs`
(`Arc<ItemEvent>`, interned times, cached whole-set answers, windowed `events_on` / `next_per_event`, a scan-equivalence
test), `app-ui/src/reminders.rs` (alarm-driven horizon, a test), small call-site edits in `shell/calendar.rs` and
`shell/home.rs`, `scripts/perf.sh` (`PERF_CALENDAR`), and ignored probes `shell/tests/calendar_perf.rs` and
`surfaces_perf.rs`. Every iCalendar property is still preserved: the expansion works on an in-memory copy and the
serialisation is asserted unchanged; the recurrence tests (including the proptests) pass.

Not met, with the cause: a day with 170 events costs a 17 ms month frame and a 48 ms week frame
([M61-025](M61-025-day-list-with-hundreds-of-events.md)); importing blocks the window and is fsync-bound
([M61-024](M61-024-ics-import-off-the-ui-thread.md)); each load and poll still parses every file
([M61-026](M61-026-calendar-skip-unchanged-files.md)); the theme picker opens in 9 ms, was 5
([M61-027](M61-027-theme-picker-first-frame.md)). Next: M61-006.
