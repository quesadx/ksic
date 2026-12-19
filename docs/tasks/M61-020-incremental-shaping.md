---
id: M61-020
title: Editor keystroke and frame cost proportional to the edit, not to the row count
phase: M61
status: todo
depends_on: [M61-017]
branch: ""
---

## Goal

A keystroke in a 1 MB note costs 28-31 ms and in a 10 MB note about 300 ms; a steady frame costs 7 ms and
58-70 ms. Every figure grows linearly with the row count because `shape_document` and `prepaint` visit every
row on every frame, even though only the edited row (and the caret rows) changed. Make an ordinary keystroke
touch only the rows whose inputs changed.

## Context

PERFORMANCE.md Run 26 (M61-002 part 1) has the baseline and the profile. `vendor/zorite-editor/src/element.rs`
`shape_for` / `shape_with` / `shape_document` (the per-row loop, about 1,000 lines of context-dependent
classification), `PackedDoc` / `ShapedDoc` in `src/lib.rs`, [M61-017](M61-017-large-note-dense-channels.md)
(the dense per-row vectors; do it first, this builds on its sparse channels), Run 13 (the same idea judged
too risky then; this task is the attempt with an exact guard).

Measured in Run 26 (callgrind, difference of two keystroke counts, 1 MB mixed note, 66,000 rows):
about 270 M instructions per keystroke, flat: the loop 15%, memcpy 5.5%, `trim`/`list_prefix`/`image_row`/
`embed_line`/`content_direction_opt` classification about 12% together, `WordCount` 8% (but 0.76 ms of wall
time: instruction share overstates a tight loop), the rest spread over 60 functions. Two micro-changes were
tried and measured as no gain in instructions (`contains("![")` guards before `image_row`/`embed_line`: the
guard cost what it skipped); an instruction count is not wall time, so judge by the probes in Run 26.

## Scope

In:

- A per-row reuse of the previous shaping for a document with no tables, math, mermaid, property panels,
  folds, selection or right-to-left row: a row is reused when its text, its incoming fence and alert state,
  its `ordered` number and its caret/selection flag equal the previous frame's; otherwise it is shaped as
  today. The code-block width back-patch and `y_acc` run over the reused rows (cheap). Any other document
  shapes in full, as now.
- A test that shapes a note with an edit in the middle, in reuse and in full mode, and compares every
  per-row channel row for row (fences, lists, ordered numbers, quotes, alerts, headings).
- Update `vendor/zorite-editor/PATCH.md`.

Out: painting, any visible change, other editors.

## Acceptance criteria

- [ ] `typing_frame_cost` 1 MB keystroke at most half of Run 26's 28-31 ms, 200 KB at most 4 ms; the
      equality test passes.
- [ ] Steady 1 MB frame no slower than Run 26; `open_note_memory` rows no larger.
- [ ] `./scripts/check.sh` passes.

## Verification

```
KSIC_BENCH_SIZES=20000,200000,1000000,10000000 cargo test --release -p app-ui --lib typing_frame_cost -- --ignored --nocapture
nix develop -c ./scripts/check.sh
```

## Log

## Result
