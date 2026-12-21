---
id: M64-006
title: Code blocks that run, part 6: spike, output inline under the block
phase: M64
status: todo
depends_on: [M64-004]
branch: ""
---

## Goal

Decide, with measurements, whether a block's output can sit directly under it in the note without
costing the editor's speed or memory, and if so how.

## Context

The editor already reserves host-drawn space for a standalone `![[target]]` line (`EmbedViewFn`,
a host `AnyView` plus a reserved row height) and for math and mermaid bitmaps (`BlockMathFn`,
`BlockMermaidFn`, a bitmap plus a logical size). Neither is anchored after a fenced block, so an
inline output needs a new "gap after block" in `vendor/zorite-editor/src/element.rs`. M61-017,
M61-018 and M61-020 (per-frame row vectors, first-frame elements, incremental shaping) say the
large-note path is the sensitive one.

## Scope

In:

- Prototype the gap after a closing fence, fed by a host view (selectable text) with a capped
  height that scrolls inside; keep the diff to the editor as small as it can be.
- Measure against the M61-009 scenarios (1 MB note open, keystroke, frame time, `RssAnon`) with
  0 and with 200 output gaps, and a note with no output at all (must be unchanged).
- Write the result: ship it (a task and the `PATCH.md` entry), keep the panel only, or write a
  `proposed` ADR, with every number and every idea rejected.

Out: shipping the feature (a follow-up task if the numbers allow it).

## Acceptance criteria

- [ ] A working prototype on a branch and a table of numbers in the Log.
- [ ] A written recommendation: ship, panel only, or ADR, with the reasons.
- [ ] No change lands on `main` except the follow-up task file and the notes.

## Verification

```
nix develop -c scripts/budget.sh probes
```

## Log

## Result
