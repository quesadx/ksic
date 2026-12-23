---
id: M61-017
title: Large notes: stop building 14 MB of per-row vectors every frame
phase: M61
status: done
depends_on: [M61-009]
branch: task/M61-017-large-note-dense-channels
---

## Goal

Make the editor's per-frame, per-row bookkeeping proportional to what changed, not to the row count.
Today a frame of a 1 MB note (66,000 rows) builds a dense `ShapedDoc` of about 210 bytes a row (14 MB:
`wrapped` 48, `backgrounds` 24, `marks` about 48, `inline_maths` 24, `rtl_rows` 32, `heights`, `wrap_rows`,
`widgets`, `tables`, `maps`): `PackedDoc::unpack` rebuilds it on every reuse frame and `shape_with` on every
edit. It is the next cost in the large-note rows of [M61-009](M61-009-memory-and-gpu.md) (memory) and
[M61-002](M61-002-daily-use-paths.md) (speed), and the reason static glibc thresholds cost 65% on a keystroke.

## Context

RAM.md Run 17 and PERFORMANCE.md Run 25. `vendor/zorite-editor/src/lib.rs` `ShapedDoc`, `PackedDoc`,
`shape_for`; `src/element.rs` `prepaint` destructures the doc into `PrepaintState` and then into the
editor's fields. The first-frame work of M61-009 (`Lines`, the provisional band) is the model.

## Scope

In:

- Share the dense doc between frames (`Rc`), or store the rarely occupied channels sparsely, so a reuse
  frame allocates nothing per row and an edit rebuilds only what its rows touched.
- Re-measure `open_note_memory` (both fixtures), `typing_frame_cost`, `open_note_cost`; then retry the
  static glibc thresholds of RAM.md Run 17 (they were -8 MB at 1 MB open and -7 MB after close).
- Update `vendor/zorite-editor/PATCH.md`.

Out: shaping behaviour, painting, any visible change.

## Acceptance criteria

- [x] A reuse frame of a 1 MB note makes no allocation proportional to the row count (heaptrack).
- [x] 1 MB keystroke and steady frame no slower than Run 25; the memory rows move (record both fixtures).
- [x] The static-threshold experiment is repeated and its result recorded.
- [x] `./scripts/check.sh` passes.

## Log

- 2026-12-22: baseline (release test profile, 3 runs): 1 MB steady frame 8.0-8.4 ms, keystroke 29-32 ms; 200 KB
  1.8-1.9 / 6.0-6.3 ms (the host was shared with other agents' builds; the A/B below is interleaved).
- 2026-12-22: `perf` cannot open any event here (`cpu-clock:u` included), so timing marks in the element (removed):
  a 1 MB steady frame spent 1,190 us unpacking the cached shaping, 420 us in measure's top walk, 1,520 us in
  prepaint, 420 us in paint's row walk, 320 us on the commit's per-row vectors.
- 2026-12-22: `Frame` (per-row channels and derived geometry behind `Rc`s, shared by the cache, prepaint and the
  editor): 1 MB steady 6.15 -> 2.36 ms. Hitbox, hover and paint walks over the visible band only: 2.36 -> 0.63 ms.
  Found and fixed on the way: `image_grips` were matched to painted images by count, wrong when an image sat
  above the viewport; now keyed by row.
- 2026-12-23: A/B against `main` 954eb62 in a second worktree, 5 interleaved rounds (PERFORMANCE.md Run 32): 1 MB
  steady 6.70 -> 0.77 ms, keystroke 23.8 -> 20.2 ms; 200 KB 1.34 -> 0.69 / 4.76 -> 4.28 ms. Memory (RAM.md Run 22):
  1 MB open +31.3 -> +27.4 MB (repeated), +44.4 -> +37.9 MB (unique); 200 KB +0.1 MB. heaptrack: editor
  allocation calls on the reuse path and measure 19 -> 0 per frame. Static glibc thresholds again: -5.5 MB at 1 MB
  open, keystroke +66%: rejected until M61-020. `perf.sh 5`: 38 ms, 9.3 MB, 6 /s (idle unchanged).
- 2026-12-23: test `shape_reuse::a_reused_frame_commits_the_same_rows_as_a_fresh_shaping`; 575 app tests pass.

## Result

Done. A big note's steady frame no longer touches every row: one shaping is frozen into a shared `Frame`
(per-row channels plus row tops, insets and row flags behind `Rc`s) that the doc cache, prepaint and the editor's
committed state share, and hitboxes, hover rects and paint walk only the rows near the viewport. 1 MB steady
frame -88% (6.70 -> 0.77 ms), 200 KB -48%, 1 MB keystroke -15%, first open -8 to -16%, 1 MB note memory -12% to
-15%; idle untouched. Not met inside this task: a keystroke still shapes every row (M61-020, now unblocked), so the
static glibc thresholds stay rejected. Vendor delta in `vendor/zorite-editor/PATCH.md`.
