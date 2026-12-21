---
id: M64-005
title: Code blocks that run, part 5: saved outputs, figures and tables
phase: M64
status: todo
depends_on: [M64-004]
branch: ""
---

## Goal

A block's last output is still there when the note is reopened (marked stale if the code changed),
and a matplotlib figure or a pandas table shows as such, not as `<Figure size ...>`.

## Context

[D-0075](../decisions/0075-run-code-blocks-behind-vault-trust.md) item 7; M64-004's budgets;
the math and image paths (`app-ui/src/shell/math.rs`, `resvg`) that already turn SVG into rasters.

## Scope

In:

- `.ksic/outputs/<note hash>.json`: per block (key: the block's text hash), the last output, run
  time, duration and exit state. Disposable and gitignored (the `.ksic/.gitignore` ksic writes
  gains one line), atomic writes through `app_core::fs`, size-capped per note and pruned when
  blocks vanish. Loaded only when the note's panel is first shown, never at open.
- Stale marking: output whose code hash differs shows as `Out of date`, muted.
- Figures: the driver replaces `plt.show()` and `Figure._repr_*` with a hook that writes an SVG to
  a temp file in the OS temp directory (never the vault) and returns its path; the panel renders
  it through the existing SVG path and deletes the file. No matplotlib is bundled or required.
- Tables: a pandas `DataFrame` and a list of rows show as aligned monospace text with a row cap
  and a "N more rows" line; no HTML engine.
- Tests: persistence round trip (proptest on the file codec), stale detection, a note without
  matplotlib still runs, the temp file is removed. Re-measure M64-004's numbers; saved outputs
  add nothing at start and a note's first panel open stays under a frame.

Out: inline output (M64-006), interactive widgets, other formats, notebooks (`.ipynb`) import.

## Acceptance criteria

- [ ] Reopening a note shows its last output, stale when the code changed; deleting `.ksic/outputs/` loses only cache.
- [ ] A `plt.plot` figure appears in the panel; a missing matplotlib gives a one-sentence error.
- [ ] M64-004's budgets still pass; start and idle numbers unchanged.
- [ ] `./scripts/check.sh` passes.

## Verification

```
nix develop -c cargo test --workspace
nix develop -c scripts/budget.sh all
scripts/ui.sh up
```

## Log

## Result
