---
id: M62-002
title: Next release (0.1.7-preview): the 50,000 cases
phase: M62
status: todo
depends_on: [M62-001]
branch: ""
---

## Goal

Close the four limits 0.1.5-preview states in its release note, all of them at "50k" scale (50,000 notes or shapes, or a
tens-of-MB PDF), then release 0.1.7-preview with the budgets re-measured (0.1.6 shipped the Calendar release, M63-006). A normal vault is not affected today; this is
about not breaking down for a big one.

## Context

The limits, with the measured number and the task that owns each (PERFORMANCE.md Run 28, Run 26; M61-006, M61-002):

| Case | Today | Goal | Task |
|---|---:|---|---|
| Garden: carry one cell + frame, 50,000 notes | 25 ms (3.1 ms at 5,000) | under one frame (16.7 ms) | [M61-028](M61-028-garden-carry-wood.md) |
| Drawing: drag one shape + frame, 50,000 shapes | 40 ms (7.7 ms at 10,000) | under one frame | [M61-029](M61-029-drawing-frames-without-tiles.md) (also release/undo/redo: 27.6 ms at 10,000, 131 ms at 50,000) |
| First index, 50,000 notes | 67 s, 2x worse than linear | linear, or off the critical path | [M61-022](M61-022-first-index-at-50k.md) |
| PDF held while hidden, 56 MB scan | file stays in memory (+56 MB) | a few KB when hidden | [M61-030](M61-030-pdf-file-held-while-hidden.md) |

## Scope

In: do the four tasks above, in that order of expected gain per effort, each with a before and after in PERFORMANCE.md and a
budget (add the ones with a stable probe to `scripts/budget.sh` and the Budgets table); then the release task for 0.1.7
(copy [M62-001](M62-001-release-0.1.5.md)): version bump, `docs/RELEASE.md`, `scripts/budget.sh all 5`, tag, Latest.

Out: features; stack, pin or vendored-crate changes (those need a `proposed` ADR first); D-0074 stays the user's call.

## Acceptance criteria

- [ ] Each of the four cases meets its goal, or the log says what was tried and why not (and files the next task).
- [ ] The Budgets table and `budget.sh` cover every case that now meets a goal.
- [ ] Start, idle `RssAnon`, CPU and wake-ups are not worse than Run 30 beyond noise.
- [ ] 0.1.7-preview released and marked Latest; `./scripts/check.sh` passes.

## Verification

```
scripts/budget.sh all 5
nix develop -c ./scripts/check.sh
```

## Log

## Result
