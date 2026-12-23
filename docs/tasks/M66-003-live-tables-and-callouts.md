---
id: M66-003
title: Inline Markdown in Live table cells, and lowercase callouts
phase: M66
status: todo
depends_on: [M66-002]
branch: ""
---

## Goal

In Live mode a table cell renders its inline Markdown (`**bold**`, `` `code` ``, `[[links]]`)
instead of the source, and a callout written `> [!note]` (lowercase, as Obsidian and the
example vault write it) renders as a callout, not as a quote that starts with `[!note]`.

## Context

- Seen under Xephyr by M66-001 and M66-002 (2026-12-23): the example vault's Welcome note
  table shows `**Garden**` and `` `calendar/` ``, and Markdown showcase's three callouts show
  `[!note]`, `[!warning]`, `[!tip]` as text.
- Cells: `vendor/zorite-editor/src/tables.rs` `paint_table_row` shapes each cell as one plain
  run. Callouts: `zorite_markdown::syntax::alert_prefix` (a registry crate, not vendored)
  matches the GitHub spelling only.
- A change to `zorite_markdown` would vendor a third crate: it needs a decision record and
  the user's sign-off first. The Reading view (kit `TextView`) is unaffected.

## Scope

In:

- Measure first: the per-frame cost of styled cells on a note with large tables.
- Cells: reuse the line styler's runs inside `paint_table_row`, with caret and hit-test
  geometry from the same shaping.
- Callouts: a case-insensitive alert prefix (decision record first if it needs a vendor).

Out:

- Block content inside cells.

## Acceptance criteria

- [ ] Welcome's table reads `Garden` in bold and `calendar/` as code in Live mode, and the
      caret still lands in the right cell character.
- [ ] Markdown showcase's callouts render as callouts.
- [ ] No regression in a large note's frame (`scripts/budget.sh probes`).
- [ ] `./scripts/check.sh` passes.

## Verification

```
scripts/ui.sh up; open Welcome and Markdown showcase; shot
nix develop -c ./scripts/check.sh
```

## Log

## Result
