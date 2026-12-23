---
id: M66-002
title: One menu anatomy and square editor blocks (kit and editor patches)
phase: M66
status: doing
depends_on: []
branch: task/M66-002-square-editor-and-menus
---

## Goal

Every menu in ksic has the top bar's anatomy (24px rows, 12px inset, 12px check slot, 14px
labels, neutral hover, 1px separators, square, no shadow, no glyph icons), and the Live
editor paints no rounded corner and starts tables on the text column. The two deviations
M66-001 left open, fixed in the two crates that draw them ([D-0076](../decisions/0076-one-menu-anatomy-and-square-editor-blocks.md)).

## Context

- Found by M66-001 (2026-12-23) under Xephyr. The user signed off the vendored patches
  ("Fix the still open", 2026-12-23).
- Kit menus: `gpui-component` 0.13.0 `src/menu/popup_menu.rs` (26px rows, 2px gaps, 4px
  inset, 2px separators).
- Editor: `vendor/zorite-editor/src/element.rs`, `tables.rs`, `lib.rs` (five menus, block
  radii, `TABLE_GUTTER`).

## Scope

In:

- Vendor `gpui-component` 0.13.0 with the menu delta; `PATCH.md`; `[patch.crates-io]`.
- `zorite-editor` delta: shared menu chrome, host menu icons, square blocks, tables on the
  text column with the row handle's outer half reachable, handles and outlines clamped to
  the visible band.
- `app-ui`: neutral menu hover, Lucide menu icons; tests; DESIGN, AGENTS (vendored crates),
  README screenshots (also the ones M66-001 changed: the View menu and the Legend bar).

Out:

- Inline Markdown inside table cells and GitHub-style callout rendering in Live mode
  (renderer features): M66-003.

## Acceptance criteria

- [ ] Kit popup menus: 24px rows, no gaps, 12px inset, 1px separators; a test holds it.
- [ ] Editor menus: the same anatomy, no shadow, no glyph icons, neutral hover.
- [ ] Editor: no rounded corner on tables, code blocks, chips, pills, handles, checkboxes or
      thumbs; a table's leading border is the text column's edge; its row handle adds and
      deletes rows from both halves; a scrolled wide table keeps the handle on screen.
- [ ] Decision record, both `PATCH.md`s, AGENTS.md vendored list, DESIGN updated.
- [ ] Start, idle `RssAnon` and idle CPU measured before and after (`scripts/perf.sh 5`).
- [ ] README screenshots refreshed; `./scripts/check.sh` passes.

## Verification

```
nix develop -c cargo nextest run -p app-ui
(cd a copy of vendor/zorite-editor with [workspace]) cargo test
scripts/perf.sh 5 (KSIC_BIN=before, then after)
scripts/ui.sh up; right-click menus, Markdown showcase, Welcome table; shot
scripts/screenshots.sh
nix develop -c ./scripts/check.sh
```

## Log

- 2026-12-23 agent: started; rescoped from "square corners" to both open items after the
  user's sign-off. Baseline release binary built from main 36a6d73 for the perf comparison.

## Result
