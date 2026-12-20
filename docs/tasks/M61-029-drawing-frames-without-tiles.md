---
id: M61-029
title: Big drawings: the frames after an edit, an undo and a zoom have no tiles
phase: M61
status: todo
depends_on: [M61-006]
branch: ""
---

## Goal

On a board of 10,000 to 50,000 shapes, a drag, a release, an undo and a zoom step each cost one frame (under 16.7 ms),
not 27 to 160 ms.

## Context

[M61-006](M61-006-garden-drawings-pdf.md) part 2 measured it (PERFORMANCE.md Run 28, release test profile, headless
frames, medians of 3 processes): the editor call of every gesture is microseconds to a few ms, and the cost is the
frame after it. A frame with no tile for the pane paints every visible shape live, about 2.7 us a shape:

| Board | steady frame | drag one shape (move + frame) | release / undo / redo frame | zoom step frame |
|---|---:|---:|---:|---:|
| 1,000 shapes | 1.3 ms | 3.2 ms | 7 to 8 ms | 1.8 ms |
| 10,000 shapes | 1.6 ms | 7.7 ms | 27 to 28 ms | 1.9 ms |
| 50,000 shapes | 3.7 ms | 40 ms | 125 to 135 ms | 36 ms |

Why: a gesture sets `allow_tiles = !editor.busy()`, so a drag paints the whole visible scene live (the moving shape
too); a release, an undo and a redo change the document, `TileCache::bump` drops every tile, and the frames until the
new tiles are rendered (about 0.5 s at 50,000 shapes, four jobs at a time) paint live again. `second frame after the
release` (tiles back) is 2.7 ms at 10,000 shapes and 7 ms at 50,000.

Tried in M61-006 and not kept (no change beyond noise, release frame 27.7 -> 27.5 ms at 10,000 shapes): one spatial
query per missing tile instead of the per-element-per-tile filter, a swatch fast path in `paint_element` that skips
the outline-only values, and the interaction's outline budget (400) for frames with no tiles. So the cost is the
swatches themselves, not the outlines or the filter.

## Scope

In, in this order, each measured alone:

1. Paint the board under a drag from tiles rendered **without the selection**: at the start of a move or a resize in
   a scene of 300 or more visible shapes, bake the visible tiles once with the selected shapes left out (the tile jobs
   take an exclusion set), paint those and the selection live. Until they are baked the frame stays live, as now.
   After the release the tiles stay valid for everything the gesture did not touch, so only the moved shapes need
   painting: no live frame storm after a release.
2. Undo and redo, and a zoom step: keep the previous level's tiles under the live paint while the new ones render
   (they are painted scaled today only when a neighbouring level exists), and skip the live paint of shapes a tile
   under them already shows.
3. If a frame with no tile at all is still over 16.7 ms at 50,000 shapes (the first frame is 137 ms), a coarser stand-in
   for it (swatches merged per pixel cell) rather than a quad per shape.

Out: how a board looks once settled, the SVG with the embedded scene format, the selection and edit behaviour.

## Acceptance criteria

- [ ] A drag move of one shape on a 10,000-shape board costs under 8 ms with its frame, and a release, an undo and a
      redo each under 16.7 ms; at 50,000 shapes under 16.7 ms for a drag move (release and undo may take 40 ms).
- [ ] A test checks that tiles baked without the selection plus the selection painted live equal the settled picture
      for a moved shape.
- [ ] Settled frames, open, pan and memory do not regress beyond noise.
- [ ] `./scripts/check.sh` passes.

## Verification

```
DUMP_DIR=/tmp/ksic-draw KSIC_BENCH_SHAPES=1000,10000,50000 cargo test --release -p app-draw --test bench write_fixtures -- --ignored --nocapture
KSIC_BENCH_DRAWINGS=/tmp/ksic-draw KSIC_BENCH_SHAPES=10000 cargo test --release -p app-ui --lib drawing_scale_cost -- --ignored --nocapture --test-threads=1
```

## Log

- 2026-12-19 agent: filed by M61-006.

## Result
