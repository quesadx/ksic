---
id: M64-004
title: Code blocks that run, part 4: the performance gate
phase: M64
status: todo
depends_on: [M64-003]
branch: ""
---

## Goal

Running code is proven not to cost the app anything it has not asked for, and its own cost is a
budget in `scripts/budget.sh`. Nothing in M64 ships in a release until this task is done.

## Context

AGENTS.md "Main focus: ultra performance"; PERFORMANCE.md "Budgets" and `scripts/budget.sh`;
RAM.md; M61-011 (web budget); D-0075 "Consequences". We do not benchmark other tools and make no
comparative claim; only ksic's own numbers are measured.

## Scope

In:

- **Unused-feature cost** (the must-not-regress set), before (M64-001's baseline) and after, median
  of 5: start to first frame, idle `RssAnon`, idle CPU, wake-ups per second, the stripped desktop
  binary size, the web bundle (must be byte-for-byte unaffected: the code is `cfg`-gated off
  wasm), a 1 MB note's open and keystroke, and the editor's first frame with 200 code blocks.
- **Used-feature cost**, new rows in `scripts/budget.sh`, recorded in PERFORMANCE.md "Budgets":
  - click to first output byte on a warm kernel (`print(1)`): ksic's overhead only;
  - first Run, start of the kernel to its first response, reported **separately** and labelled
    as the interpreter's;
  - frame time on the UI thread while a block prints 100 MB (must stay inside the frame budget);
  - ksic's `RssAnon` with a live kernel and with the output panel full (the cap bounds it), with
    the Python process's RSS listed apart, not hidden and not claimed;
  - after Stop, shutdown and tab close: no Python process, no ksic thread left, `RssAnon` back
    within noise of idle.
- A `scripts/perf.sh` scenario (`run`) that drives these on a scratch vault so they repeat.
- Record the run as the next PERFORMANCE.md Run and a RAM.md Run; update the README only with
  measured numbers.
- **Ultra rule:** a number that misses its budget is fixed or the feature stays behind a runtime
  switch (`run.enabled`, default off in user config) while a `proposed` ADR with a prototype and
  every idea tried is written for the user; it is not closed as "good enough".

Out: new features; tuning Python itself.

## Acceptance criteria

- [ ] Every unused-feature number is within noise of the baseline (the table is in the Log).
- [ ] Every used-feature number has a measured value and a budget in `budget.sh`; `budget.sh all` passes.
- [ ] The flood test holds the frame budget and ksic's memory under the cap.
- [ ] The web bundle is unchanged (`budget.sh size`).
- [ ] `./scripts/check.sh` passes.

## Verification

```
nix develop -c scripts/budget.sh all
nix develop -c scripts/perf.sh run
nix develop -c ./scripts/check.sh
```

## Log

## Result
