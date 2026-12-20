---
id: M62-003
title: Garden wind never drops to dead air
phase: M62
status: doing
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
- [ ] Idle CPU with the Garden in front is recorded (the dead-calm days now repaint).
- [x] `./scripts/check.sh` passes.

## Log

- 2026-12-20: start.
- 2026-12-20: `CALM` = 0.06 floors `Wind::at`; test `no_real_moment_is_dead_air`; DESIGN Garden wind and Ambient updated; check.sh green.
- 2026-12-20: idle CPU on dead-calm days NOT measured (about 1 day in 15 now repaints at 20 fps while the Garden is in front); run `scripts/perf.sh` before merging.
