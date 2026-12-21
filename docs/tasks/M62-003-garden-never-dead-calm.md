---
id: M62-003
title: Garden wind never drops to dead air
phase: M62
status: done
depends_on: []
branch: task/M62-003-garden-never-dead-calm
---

## Goal

About one day in fifteen the Garden wind is below `STILL` all day, so the world looks frozen (reported 2026-12-20, a dead-calm
date). Give every moment a tiny breath so the plants always sway a little.

## Scope

In: a floor under the wind level (`CALM`), DESIGN's Garden wind paragraph, a test. Out: the shape of the day curve, `BEND`,
gust periods.

## Acceptance criteria

- [x] No date or hour has a wind level under `CALM`, and `CALM` is above `STILL` so it moves.
- [x] Switched off and reduced motion still draw dead air.
- [x] Idle CPU with the Garden in front is recorded (the dead-calm days now repaint): by reference, see the 2026-12-20 release log below.
- [x] `./scripts/check.sh` passes.

## Log

- 2026-12-20: start.
- 2026-12-20: `CALM` = 0.06 floors `Wind::at`; test `no_real_moment_is_dead_air`; DESIGN Garden wind and Ambient updated; check.sh green.
- 2026-12-20: idle CPU on dead-calm days NOT measured (about 1 day in 15 now repaints at 20 fps while the Garden is in front); run `scripts/perf.sh` before merging.
- 2026-12-20 (release 0.1.6, M63-006): the open box is closed by reference, not by a new number. A dead-calm day now costs what the
  other 14 in 15 already cost: the recorded windy frame, about 3% of a core while the Garden is in front and the window is active
  (PERFORMANCE.md, M37-011: the windy frame equals the dead-air frame, 1.62 vs 1.61 ms, at 20 frames a second). A direct
  measurement was tried with a `PERF_GARDEN` mode in `perf.sh` and dropped: under headless sway the window is never "active", and
  an inactive window never runs the wind loop, so it read 0 ms on every day and would have been a false number. The shipped
  budgets (start, idle memory, CPU, wake-ups) do not open the Garden and are unchanged.

## Result

The wind never drops below `CALM` (0.06); switched off and reduced motion still draw dead air. Released in 0.1.6-preview.
