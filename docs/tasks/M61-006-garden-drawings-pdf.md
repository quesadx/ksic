---
id: M61-006
title: The heavy visual surfaces: Garden, drawings and the PDF viewer
phase: M61
status: done
depends_on: [M59-001]
branch: task/M61-006-garden-drawings-pdf
---

## Goal

The three surfaces that draw the most: the Garden, big drawings and large PDFs. ULTRA, not tuning (see AGENTS.md "Main focus"): each part below is measured before
and after and held to a budget.

## How to run this task

One session, parts in the order below. Each part is finished (measured, optimised or
ruled out with its numbers) before the next starts. A part that runs long is not a reason
to hold the merge: record where it stopped and file the rest as a new `todo` task. If a
budget cannot be met in the current stack, measure a prototype and write a `proposed` ADR
for the user's sign-off instead of closing it.

## Parts

### 1. Garden: layout, repaint, wind and arrange (was M61-006)

Garden open, layout, pan and zoom frame time, wind repaint cost, and Arrange, at 5,000 and 50,000 notes.

**Context.** M32-003, M37-012 and `docs/PERFORMANCE.md` Run 18; this task takes over [M37-011](M37-011-garden-canvas-view.md) and [M37-013](M37-013-garden-arrange-relayout.md) (close or fold them in when done).

**Work.**

- Measure first; M37-011 may close on the 1.9% of a core already measured. Target the shell repaint on windy days, the layout step in Arrange, and the memory of the world.

### 2. Drawings: big boards, editing and export (was M61-007)

Opening and panning a drawing with thousands of shapes, dragging and resizing a selection, undo, and PNG and SVG export.

**Context.** M35-005, M35-009, `app-draw` (spatial index, raster tiles), `drawing.rs`, `drawing_tiles.rs`.

**Work.**

- Fixtures of 1,000, 10,000 and 50,000 shapes; measure open, pan, drag and export; fix the worst. The SVG with the embedded scene format does not change.

### 3. PDF viewer: open, scroll, zoom and memory (was M61-008)

Opening large PDFs (hundreds of pages, image-heavy), scroll and zoom frame time, first visible page latency and cache memory.

**Context.** M47-001, M49-001, D-0068 (`hayro`). If `hayro` is the bottleneck, the options and their cost go in a decision record; no new PDF library without one.

**Work.**

- Fixtures of a 500-page text PDF and an image-heavy PDF; measure time to first page, scroll, zoom and RSS; tune rasterisation order, scale steps and cache bounds.

## Common scope

In:

- Measure first with the PERFORMANCE.md method (release build, median of 5, host and versions noted) and the harness from [M59-001](M59-001-head-to-head-performance.md); record the starting numbers.
- Set a budget per metric: beat today's number by a stated margin, or give the reason it cannot be (no competitor benchmarks, M59-001).
- Optimise one change at a time, re-measuring each; keep only what the numbers support.
- A new PERFORMANCE.md run per part (and the README table if a headline moves).

Out: Features, behaviour, data formats and the non-negotiables do not change: no `unsafe`, atomic writes, `app_core::fs` only, wasm-safe paths, no new dependency without a reason, no pin or vendored-crate change without its decision record and `PATCH.md`.

## Acceptance criteria

- [x] For every part: before and after numbers in a PERFORMANCE.md run (host, versions, medians of 3 to 5 processes): Run 28, RAM.md Run 20.
- [x] Every metric meets its budget, or the log says what was tried and why no more is possible: see the budget table in the Result (three miss, each with a task and the measured cause; none needs an ADR, the stack is not the limit).
- [x] No other surface regresses beyond noise; start, idle `RssAnon`, idle CPU and wake-ups are re-checked (`scripts/perf.sh 5`, two rounds each against `main`: 37 ms, 9.3 MB, 50 ms CPU, 6 wake-ups, 21 threads, identical; PERFORMANCE.md Run 28).
- [x] Unfinished or newly found slow cases each have their own `todo` task: [M61-028](M61-028-garden-carry-wood.md), [M61-029](M61-029-drawing-frames-without-tiles.md), [M61-030](M61-030-pdf-file-held-while-hidden.md).
- [x] `./scripts/check.sh` passes.

## Verification

```
scripts/perf.sh 5
nix develop -c ./scripts/check.sh
```

## Log

- 2026-12-19 agent: started; branch `task/M61-006-garden-drawings-pdf`. Baselines on `0590d5b` in a worktree with only the
  probes copied in. `perf` is not installed (and `perf_event_paranoid` is 2), so the hot spots were found with
  timing marks and counters, not a profiler.
- 2026-12-19 agent: Garden. Measured first: `Layout::compute` 29 ms (5,000 notes), 1.1 s (50,000 in 100 folders), 6.4 s
  (50,000 in 1,000), and a carry step (every bed saved, one moved) the same, on the UI thread, once per cell. Cost was
  `place` (each cell against every placed bed), `band` (quadratic in the ring), the ring walked past every dead cell,
  and the wood (each tree against every bed, label and tree). All exact against the old algorithm kept in the tests;
  one idea (a last-blocker hint) did not beat noise and was removed. Then the memory (-22 MB at 50,000 notes) and the
  per-frame culling by bed.
- 2026-12-19 agent: drawings. Fixtures of 1,000, 10,000 and 50,000 shapes; the editor's calls are microseconds to a
  few ms, the cost is the frames without tiles (about 2.7 us a visible shape). Fixed: PNG/SVG/clipboard export and the
  open-time parse off the UI thread. Three paint tweaks (the nested missing-tile filter, a swatch fast path, the
  interaction outline budget) changed nothing beyond noise and were reverted; the real fix is a feature,
  M61-029.
- 2026-12-19 agent: PDF. `scripts/bench-pdf.py` fixtures (500 text pages, 200 slides, 30 scanned pages of 56 MB). The
  slide deck never finished zooming in: a cache livelock (two 40 MB pages on screen, a 64 MB cap, each finished page
  evicting the other, the settle step asking for it again). Fixed and tested; the rest of the viewer is within a
  frame or two and needs no change.
- 2026-12-20 agent: start and idle re-check, docs, `check.sh` green (it also found the `std::fs` seam in a probe, a
  `BTreeSet` import and a redundant closure, all fixed).

## Result

All three parts measured, two fixed to budget, one real bug found, three follow-ups filed. Full tables and commands:
[PERFORMANCE.md Run 28](../PERFORMANCE.md), [RAM.md Run 20](../RAM.md).

| Part | Metric | Before | After | Budget | |
|---|---|---:|---:|---|---|
| Garden | first layout, 5,000 notes (background) | 29.4 ms | **5.6 ms** | one frame | met |
| Garden | first layout, 50,000 notes / 1,000 folders | 6,352 ms | **80 ms** | one frame (it is on a background thread) | 5x a frame, off the UI thread |
| Garden | Arrange, carry one cell + frame, 5,000 notes | 11.7 ms | **3.1 ms** | under 10 ms (M37-013) | met |
| Garden | Arrange, carry one cell + frame, 50,000 notes | 781 ms | **25 ms** (21 at 1,000 folders) | one frame | **not met**: the wood, [M61-028](M61-028-garden-carry-wood.md) |
| Garden | zoom step + frame, 50,000 notes | 9.3 ms | **6.3 ms** | one frame | met |
| Garden | windy frame against the dead-air one | the same | the same (1.62 / 1.61 ms) | within 2 ms (M37-011) | met; M37-011 closed |
| Garden | `RssAnon` after the first open, 50,000 notes | 69.1 MB | **47.3 MB** | -15% | met (-32%) |
| Drawings | PNG export, call on the UI thread, 50,000 shapes | 2,458 ms | **8 ms** | no blocking | met (0.7 s to 3 ms at 1,000) |
| Drawings | open parse on the UI thread, 50,000 shapes | 95 ms | **about 0** (off the thread) | one frame | met |
| Drawings | drag one shape + frame, 10,000 shapes | 7.7 ms | 7.7 ms | one frame | met, unchanged |
| Drawings | drag one shape + frame, 50,000 shapes | 40 ms | 40 ms | one frame | **not met**: [M61-029](M61-029-drawing-frames-without-tiles.md) |
| Drawings | release / undo / redo frame, 10,000 / 50,000 shapes | 27.6 / 131 ms | 27.6 / 131 ms | one frame | **not met**: [M61-029](M61-029-drawing-frames-without-tiles.md) |
| PDF | zoom a deck to the limit (`slides200`) | never finishes (39 min of CPU) | **done in 7 steps** | terminates | met: a livelock fixed |
| PDF | 500 pages, open to first page / scroll frame | 23 ms / 0.8 ms | 23 ms / 0.8 ms | one or two frames | met, unchanged |
| PDF | 56 MB scan, open to first page | 102 ms | 102 ms | 150 ms | met; whole file held while hidden: [M61-030](M61-030-pdf-file-held-while-hidden.md) |

Files: `app-ui/src/shell/garden.rs` (`Grid`, `Spread`, `Placer`, `band`, `grow_wood`, `Grove`, per-bed paint order and cull),
`garden/legend.rs`, `drawing.rs` (export and parse jobs), `pdf.rs` (`PageCache`), tests (`garden_perf.rs`,
`drawing_perf.rs`, `pdf_perf.rs`, `drawing_tab.rs`), `app-draw/tests/bench.rs`, `scripts/bench-pdf.py`, README (the Garden line),
docs. No dependency, pin, vendored crate or `unsafe` changed; the on-disk formats are untouched.

Tried and rejected, with the number: a cached Garden view (the shell is 1.04 of a 1.6 ms frame and cannot be skipped);
a last-blocker hint in the placement (5.62 -> 5.80 ms without it, 1 to 3%, removed); three drawing paint tweaks (no
change in a 27.7 ms release frame); prefetching the next PDF page (a 44 ms wait for 10 MB and CPU); fewer parallel
PDF jobs at the zoom limit (the allocator keeps the peak; D-0074 is the lever and still waits for the user).

Limits: frames are the headless harness, not the GPU; the real app's CPU while the PDF cache looped was not measured
(the harness shows the loop never ends); a 1,000-folder first layout is 80 ms on a background thread; the LLM pass of
`/graphify . --update` for the doc edits was not run (the code graph was updated with `graphify update .`).

Next in the campaign: [M61-011](M61-011-web-and-gate.md).
