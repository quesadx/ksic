---
id: M61-028
title: Garden carry step at 50,000 notes: the wood is grown again on every cell
phase: M61
status: todo
depends_on: [M61-006]
branch: ""
---

## Goal

Carrying a bed in Arrange stays under one frame (16.7 ms) on a Garden of 50,000 notes.

## Context

[M61-006](M61-006-garden-drawings-pdf.md) part 1 took a carry step from 781 to 25 ms at 50,000 notes in 100 folders
(and from 9.6 to 1.5 ms at 5,000 notes). A step is one `Layout::compute` with every bed saved where it stands;
`place` is about 1 ms of it now, and what is left is the wood (about 16 ms for 12,000 trees, regrown from the beds'
seeds on every step), the 50,000 spots (about 3 ms) and the paint order (about 2 ms), plus a 2.6 ms frame. PERFORMANCE.md Run 28.

## Scope

In: a carry step that keeps the trees of every bed the carried one did not touch and grows again only the carried
bed's grove and any tree its new place or its old one changes (a tree is dropped when it now stands on or in
front of a bed, on a label or under another canopy, and a freed place may let a bed's earlier-rejected draw
stand). The result must be the wood a full `grow_wood` gives (the test compares the two, as
`the_gridded_wood_is_the_wood_every_tree_tested_against_all_would_grow` does), or the task says plainly where it
differs and why that is the better picture.

Out: the look of the wood, the saved cells, the first layout.

## Acceptance criteria

- [ ] A carry step on 50,000 notes in 100 folders costs under 12 ms of `Layout::compute` (release, median of 5).
- [ ] The wood after a carry and after the drop equals a full `grow_wood`, or the difference is argued and tested.
- [ ] `./scripts/check.sh` passes.

## Verification

```
KSIC_BENCH_NOTES=50000 KSIC_BENCH_FOLDERS=100 cargo test --release -p app-ui --lib garden_load_phases -- --ignored --nocapture
KSIC_BENCH_NOTES=50000 cargo test --release -p app-ui --lib garden_scale_cost -- --ignored --nocapture --test-threads=1
```

## Log

- 2026-12-19 agent: filed by M61-006.

## Result
