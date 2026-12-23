---
id: M66-002
title: Square corners and the text column for tables, code and callouts in the Live editor
phase: M66
status: todo
depends_on: []
branch: ""
---

## Goal

The Live editor's own blocks follow DESIGN's "no rounded corners" and sit on the note's text
column: a table's outer border, code blocks, callouts and the table row/column handles are
square, and a table starts at the text's left edge instead of 22px past it.

## Context

- Found by M66-001 (2026-12-23) under Xephyr: `vendor/zorite-editor/src/element.rs` paints
  the Grid table border with `Corners::all(px(6.))` (line ~1926), code and callout boxes
  with 4-6px radii (lines ~2341, 4501, 4578, 4659), checkboxes with 3px, and offsets a table
  by `TABLE_GUTTER`. Inline Markdown inside table cells (`**bold**`, `` `code` ``) shows as
  source in Live mode.
- This is a change to a vendored crate: AGENTS.md (vendored crates) and the UI role need a
  `proposed` decision record and the user's sign-off first, plus a new `PATCH.md` entry.

## Scope

In:

- A decision record for the patch, then the patch: radius 0 for the block boxes (keep the
  caret and the checkbox if the user prefers), and the table on the text column.

Out:

- Inline Markdown inside table cells (a renderer feature, its own task).

## Acceptance criteria

- [ ] Decision record accepted by the user.
- [ ] Tables, code blocks and callouts are square in Live mode; a table's left edge is the
      text's left edge (Xephyr shot of the example vault's Welcome note).
- [ ] `PATCH.md` lists the patch; `./scripts/check.sh` passes; no start, memory or CPU change.

## Verification

```
scripts/ui.sh up; open Welcome and Markdown showcase; scripts/ui.sh shot
nix develop -c ./scripts/check.sh
```

## Log

## Result
