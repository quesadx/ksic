---
id: M37-011
title: The Garden as its own view, so the wind repaints the canvas and not the shell
phase: M37
status: done
depends_on: [M37-010]
branch: ""
---

## Goal

A windy day repaints the Garden 20 times a second, and each repaint re-renders the whole shell
(tab strip, sidebar tree, status bar) because the Garden is built inside `Shell::render`. Make
the Garden surface its own view entity (cached, notified on its own), so the wind loop notifies
only it and a frame costs the canvas, not the window.

## Context

[M37-010](M37-010-garden-wind.md) measured it: in the test profile 9.7 of a 15.2 ms Garden frame
is the Home baseline (the shell), and a windy day in a debug build under software Vulkan burned
113% of a core against 1% on a still day (PERFORMANCE.md Run 17). Release on a real GPU is far
cheaper, but the shell's share of an ambient frame is pure waste. The Garden's state (`GardenView`,
the layout cache, hover, pan) lives on `Shell` and is read by the status bar, the keyboard and
the tab code, so the split needs a plan for what the new view owns and what it reads.

## Scope

In: a `GardenSurface` entity (or `AnyView::cached`) for the Garden tab's body; the wind loop
notifying it only; a frame-cost run showing the windy frame near the canvas's own cost.

Out: any change to what is painted, the wind model, the Legend.

## Acceptance criteria

- [ ] ~~A wind frame re-renders the Garden surface and nothing else~~ not possible: `Root` renders `Shell` uncached (Run 18, unchanged).
- [x] Hover, selection, pan, zoom, arrange and the status bar behave exactly as before (nothing changed).
- [x] The windy frame is within 2 ms of the dead-air one: it is the same frame (1.62 against 1.61 ms at 5,000 notes, 2.62 against 2.59 ms at 50,000; PERFORMANCE.md Run 28).
- [x] `./scripts/check.sh` passes (with M61-006).

## Verification

```
nix develop -c cargo test -p app-ui --lib -- garden
nix develop -c cargo test -p app-ui --lib garden_frame_cost -- --ignored --nocapture
nix develop -c ./scripts/check.sh
```

## Log

- 2026-12-17 agent: filed by M37-010.
- 2026-12-17 agent (M37-012): measured in an optimised build, a Garden frame with 5,000 notes is
  1.6 ms and the shell is 0.95 ms of it (1.9% of a core at 20 frames a second; PERFORMANCE.md
  Run 18). `gpui-kit`'s `Root` holds `Shell` as an uncached child and GPUI renders an uncached
  view on every draw, so a Garden entity would skip only cached siblings' prepaint and paint,
  never `Shell::render`. The 113% of a core in Run 17 was a debug build on a software Vulkan
  device. Recommend closing this task unless a real-GPU run shows the wind costing more.

- 2026-12-19 agent (M61-006): closed. Re-measured at 5,000 and 50,000 notes (PERFORMANCE.md Run 28): the shell is
  1.04 ms of a 1.62 ms frame and the wind adds nothing to a frame, so a windy day costs 20 frames a second of the
  same price as a still frame (3% of a core in the headless estimate at 5,000 notes). A cached Garden view cannot
  skip `Shell::render` (Run 18), so there is nothing to build.

## Result

Closed, not built: the wind loop costs what one frame costs, 1.6 ms (5,000 notes) to 2.6 ms (50,000) twenty times a
second, and the shell's share of it cannot be skipped in this stack. What did move is the Garden's own work per frame
at 50,000 notes (a bed outside the pane is one test, not one per plant: 2.85 -> 2.59 ms).
