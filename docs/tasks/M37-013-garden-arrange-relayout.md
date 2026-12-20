---
id: M37-013
title: Carrying a bed in Arrange relays the world out once per cell step
phase: M37
status: done
depends_on: [M37-012]
branch: ""
---

## Goal

Dragging a bed across a large garden stays as smooth as a pan: a step from one cell to the next
no longer searches the cells of every other bed again.

## Context

[M37-012](M37-012-garden-speed.md) cut `Layout::compute` from 543 to 34.7 ms for 5,000 notes in
100 folders and made a zoom keep the cells it had chosen. `garden_carry` still calls
`relayout`, which runs the whole placement each time the bed enters a new cell, because the
carried bed's saved cell changed. At 100 folders that is about 35 ms a step (26 ms of it the
search for the unsaved beds' cells, which land on the same cells again). A garden of a few dozen
folders is under 10 ms and needs nothing.

## Scope

In: when a carried bed moves, keep every other bed's cell unless the move frees or takes a
cell one of them was bumped for (the bed's old and new claim), and test the result against
`place_reference`. Measure with `garden_load_phases` and a headless carry.

Out: anything painted, the saved file format, the first-load layout.

## Acceptance criteria

- [x] A cell step during a carry on the 100-folder fixture costs under 10 ms (opt build): 1.5 ms at 5,000 notes (was 9.6 ms), 3.1 ms with its frame.
- [x] The cells after a carry are the cells a full placement would give: a carry step *is* a full placement (`Layout::compute`) made cheap, and `the_fast_placement_picks_the_cells_the_plain_search_does` compares it with the plain search.
- [x] `./scripts/check.sh` passes (with M61-006).

## Verification

```
nix develop -c cargo test -p app-ui --lib -- garden
nix develop -c cargo test -p app-ui --lib garden_load_phases -- --ignored --nocapture
```

## Log

- 2026-12-17 agent: filed by M37-012.
- 2026-12-19 agent (M61-006): taken over and done there. The cost was not the cells (a carry saves every bed where
  it stands, so placement is the cheap claims-only path) but the wood: every step grew the whole wood again, each
  tree tested against every bed, label and tree. See PERFORMANCE.md Run 28.

## Result

Done inside [M61-006](M61-006-garden-drawings-pdf.md): a carry step on 5,000 notes in 100 folders went 9.6 -> 1.5 ms
(`Layout::compute`), and at 50,000 notes 781 -> 25 ms. What is left at 50,000 notes is the wood (16 ms of it);
filed as [M61-028](M61-028-garden-carry-wood.md).
