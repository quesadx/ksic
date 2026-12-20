---
id: M62-004
title: Garden sky: volumetric clouds, shadows, fog, god rays and bloom
phase: M62
status: doing
depends_on: []
branch: task/M62-004-garden-sky
---

## Goal

The Garden gets a living sky: drifting volumetric clouds that cast soft shadows on the beds, a ground haze, light
shafts through the gaps and a bloom on lit cloud edges, all in the hour's light. The user can switch it off.

## Context

- The Garden paints GPUI paths; GPUI has no custom shader hook, and a GPU shader pass needs a vendored-crate patch
  (an ADR and the user's sign-off first). So the raymarch runs on the CPU, **baked** off the UI thread into two small
  tileable textures, and the GPU composites them every frame as textured quads (drift is an offset, not a re-march).
- [daylight.rs](../../app-ui/src/shell/daylight.rs) owns the hour; [wind.rs](../../app-ui/src/shell/garden/wind.rs) the day's character.

## Scope

In: `garden/sky.rs` (3D density volume, sun march, ground shadow march, haze, shafts, bloom, tile bake), the paint and
bake wiring in `garden.rs`, `Daylight::sky`, the `garden_sky` layout key, View > Garden sky and `Toggle garden sky`,
DESIGN, tests.

Out: a GPU raymarch pass (needs an ADR, filed as a follow-up), clouds in the first-run preview, bloom on plant heads.

## Acceptance criteria

- [ ] Clouds, shadows, haze, shafts and bloom draw in the hour's light and follow the day (cover, haze).
- [ ] The textures tile without a seam and drift on a pure function of the clock (no step at midnight).
- [ ] View > Garden sky and the palette command switch it off and on, saved in the layout file; off, nothing is baked or painted.
- [ ] Reduced motion freezes the drift; the bake runs off the UI thread.
- [ ] Idle CPU and RSS with the Garden in front recorded before and after.
- [ ] `./scripts/check.sh` passes.

## Log

- 2026-12-20: start.
