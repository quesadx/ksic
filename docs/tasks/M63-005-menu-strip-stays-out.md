---
id: M63-005
title: The menu strip stays out until its X; the jump control yields
phase: M63
status: done
depends_on: []
branch: task/M63-005-menu-strip-stays-out
---

## Goal

The top bar's File, View, Settings and Help strip no longer folds by itself: running a row
or clicking elsewhere only closes the open menu, and the trigger (an X while the strip is
out) folds it. When a narrow window or high zoom lets the open strip reach the centred
**Go to note** control, that control hides until the strip folds, so the two never paint
over each other.

## Context

The user's own change (2026-12-20), committed by the agent for release 0.1.6. DESIGN.md
"Top bar" paragraph; `scale::TOP_JUMP`.

## Scope

In: `top_bar.rs` (no outside-click or run-a-row fold, `strip_covers_jump`), `scale::TOP_JUMP`,
the chrome and calendar-tab tests that assumed the old fold, DESIGN.md.
Out: anything else in the top bar.

## Acceptance criteria

- [x] A click outside or a run row keeps the strip; only the X folds it.
- [x] `top-bar-jump` is absent while the strip reaches it and back when it folds.
- [x] `./scripts/check.sh` passes.

## Log

- 2026-12-20 agent: the user's uncommitted edits on `main` were committed unchanged as this
  task, then rebased onto M63-004 (conflicts only in `scale.rs`, `DESIGN.md` and the
  calendar tab test file, kept both sides).

## Result

Done as the user wrote it; tests `the_menu_strip_folds_only_when_its_x_is_clicked` and
`the_menu_strip_never_paints_over_the_jump_control` cover it.
