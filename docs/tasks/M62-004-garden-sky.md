---
id: M62-004
title: Garden sky: volumetric clouds, shadows, fog, god rays and bloom
phase: M62
status: done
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

- [x] Clouds, shadows, haze, shafts and bloom draw in the hour's light and follow the day (cover, haze).
- [x] The texture tiles without a seam and drift on a pure function of the clock (no step at midnight).
- [x] View > Garden sky and the palette command switch it off and on, saved in the layout file; off, nothing is baked or painted.
- [x] Reduced motion freezes the drift; the bake runs off the UI thread.
- [x] Idle CPU and RSS with the Garden in front recorded before and after.
- [x] `./scripts/check.sh` passes.

## Log

- 2026-12-20: start.
- 2026-12-20: `garden/sky.rs`: periodic 4-octave value-noise volume (128x64x16, built once), a view raymarch per texel
  (10 steps, a 4-step sun march, thickness as a bump for relief), a 10-step ground shadow march with a penumbra blur,
  mist, beams and bloom, composited into one 258x130 BGRA image (the tile plus a wrapped border). `Daylight::sky`
  and a per-key `sun` level give the light; the day's hash gives cover and haze; a bright ground (light theme) takes
  darker clouds, stronger shadows and less mist.
- 2026-12-20: bugs found by looking at the output, not by tests: an xor-of-products hash left rectangular holes in
  the noise's tail (chained `scramble` rounds now); a blur's running sum went a hair negative and `powf` made it NaN
  (clamped in `blur`); tiles seamed at the quad edge (a one-texel wrapped border, the clip rect is the tile).
- 2026-12-20: bake time, release, whole unit test (volume once plus two bakes): 80 ms, so about 35 ms a bake on a
  worker thread, once a minute. Atlas image 258x130x4 = 134 KB, volume 131 KB.
- 2026-12-20: CPU with the Garden in front, release build, 1920x1080, Xephyr (llvmpipe, so the GPU work is on the CPU:
  an upper bound, not a real GPU), 10 s, `/proc/<pid>/stat`: wind only (sky off) 231% of a core, wind + sky 258%, sky only
  (200 ms frames) 88%, wind and sky off 0.5%. Two image layers first cost 278% (+49 points); one merged image
  costs +27. `RssAnon` with the Garden loaded: +0.7 MB with the sky (43.7 -> 44.5 MB Xephyr; 13.4 -> 14.2 MB on a private
  headless sway with the real GPU, where the window is never active so there is no frame cost to read).
- 2026-12-20: Xephyr evidence (debug and release): dawn (plum and coral), day, afternoon, golden (amber over red shadows),
  dusk, night (dim blue haze), light theme at day (grey cloud, faint shadow) and dusk (lilac); View > Garden sky and the
  palette command switch it off and back; saved as `garden_sky=0`. A private sway with the real GPU (`grim`) showed the
  same picture with no seam. Not done: a before/after of start time and idle wake-ups; the sky runs only with the
  Garden rendered, so start is unchanged by construction (nothing new on the first frame of other views).
- 2026-12-20: `./scripts/check.sh` green (clippy, tests, deny, wasm, budgets: desktop 57.47 of 58.5 MB).

## Result

The Garden has a sky, on by default and switched off by View > Garden sky (or `Toggle garden sky`; `garden_sky=0` in the
layout file). Clouds, soft shadows on the beds, mist, light shafts and bloom come from a CPU raymarch baked once a minute
off the UI thread into one tileable image; the GPU composites it as a few quads and drift is an offset, never a re-march.

Honest limits:

- **It is not a GPU shader.** GPUI gives no shader hook; a per-frame GPU raymarch needs a vendored-GPUI patch, which is a
  stack change. Filed as [M62-005](M62-005-garden-sky-gpu-pass.md) (ADR first).
- Light and shade are straight alpha (no additive blend in the sprite shader), so bloom and shafts are pale colour over
  the world, and the bloom is of the clouds' rims only, not of the plants' flowers.
- The sky is not in the first-run preview or the Legend, and it appears all at once when the first bake lands
  (about 40 ms after the Garden opens); there is no fade-in (a new motion needs DESIGN's Motion section).
- CPU: on a real GPU the cost should be a few textured quads (not measured; the headless-sway window is never active);
  the Xephyr number above is a software-rendered upper bound. M62-003's own idle-CPU line is still open.
- `docs/` changed (DESIGN, PRODUCT): `/graphify . --update` was not run.
