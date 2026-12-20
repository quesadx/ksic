---
id: M61-011
title: Web build size and load, then budgets and the regression gate
phase: M61
status: done
depends_on: [M59-001, M61-001, M61-002, M61-005, M61-006, M61-009]
branch: task/M61-011-web-and-gate
---

## Goal

The web bundle, then lock every number won so far behind a budget and a script that fails on regression. Runs last. ULTRA, not tuning (see AGENTS.md "Main focus"): each part below is measured before
and after and held to a budget.

## How to run this task

One session, parts in the order below. Each part is finished (measured, optimised or
ruled out with its numbers) before the next starts. A part that runs long is not a reason
to hold the merge: record where it stopped and file the rest as a new `todo` task. If a
budget cannot be met in the current stack, measure a prototype and write a `proposed` ADR
for the user's sign-off instead of closing it.

## Parts

### 1. Web build: bundle size and first load (was M61-011)

Download size, time to first frame in a browser, memory and frame time of the wasm build (the release bundle is 36 MB today).

**Context.** M34-004, M34-008, `scripts/build-web.sh`, D-0058 (seam and entry only; D-0072 withdrew Nextcloud). Measure on a cold cache and a warm one.

**Work.**

- Break the bundle down by crate and asset (wasm, fonts, theme data, sample vault); try `wasm-opt`, size profiles, splitting and compression; measure in Chromium and Firefox. No toolchain or pin change without an ADR.

### 2. Performance budgets and a regression gate (was M61-012)

The numbers won in M61 stay won: each headline metric has a written budget, and a script
fails when a change breaks it.

**Context.** `scripts/perf.sh`, `scripts/check.sh`, `docs/PERFORMANCE.md`, the budgets set in the other M61 tasks.

**Work.**

- `docs/PERFORMANCE.md` gains a Budgets table: metric, budget, how measured, current value.
- A script that runs the cheap, stable probes (headless frame and keystroke times, data
  benchmarks, wasm bundle size) and fails over budget with a margin for noise; wired into
  `check.sh` only for checks that are stable on a shared runner, the rest documented as a
  manual pre-release step.
- The release task template asks for the budgets to be re-measured.

## Common scope

In:

- Measure first with the PERFORMANCE.md method (release build, median of 5, host and versions noted) and the harness from [M59-001](M59-001-head-to-head-performance.md); record the starting numbers.
- Set a budget per metric: beat today's number by a stated margin, or give the reason it cannot be (no competitor benchmarks, M59-001).
- Optimise one change at a time, re-measuring each; keep only what the numbers support.
- A new PERFORMANCE.md run per part (and the README table if a headline moves).

Out: Features, behaviour, data formats and the non-negotiables do not change: no `unsafe`, atomic writes, `app_core::fs` only, wasm-safe paths, no new dependency without a reason, no pin or vendored-crate change without its decision record and `PATCH.md`.

## Acceptance criteria

- [x] For every part: before and after numbers in a PERFORMANCE.md run (host, versions, median of 5). Run 29.
- [x] Every metric meets its budget, or the log says what was tried and why no more is possible (or points at the `proposed` ADR). The web budget is met (45.0 -> 24.9 MB); what is left is [M61-031](M61-031-web-bundle-dependency-weight.md), which needs an ADR before any dependency feature is cut.
- [x] No other surface regresses beyond noise; start, idle `RssAnon`, idle CPU and wake-ups are re-checked (37 ms, 9.3 MB, 50 ms, 6 /s; desktop code did not change).
- [x] Unfinished or newly found slow cases each have their own `todo` task: M61-031.
- [x] `./scripts/check.sh` passes.

## Verification

```
scripts/perf.sh 5
nix develop -c ./scripts/check.sh
```

## Log

- 2026-12-20 Baseline: `scripts/build-web.sh --release` (opt-level 3, 8 min 39 s cold): `ksic_bg.wasm` 45.04 MB, brotli 9.57 MB (36.4 MB in M34-004), `ksic.js` 174 KB.
- 2026-12-20 twiggy and `wasm-tools objdump`: the function-name section is 6.09 MB of the file (shipped, never read), `.rodata` 7.85 MB, code 30.97 MB. Removing the names with `wasm-bindgen --remove-name-section`: 38.95 MB, brotli 9.15.
- 2026-12-20 `wasm-opt` rejected (brotli larger, see Run 29); opt-level `s` then `z` for the web build only: 28.8 and 24.9 MB, brotli 7.77 and 7.16 MB. Chromium probe: cold 10 Mbit/s 9.09 -> 6.62 s, renderer 315 -> 206 MB, pointer move +14% main-thread time. Same 44 console lines and error count as the baseline.
- 2026-12-20 `scripts/budget.sh` (size, probes, perf), budgets from three probe runs and a 5-run `perf.sh`; `size` wired into `check.sh`; an over-budget run exits 1 (`WASM_RAW_BUDGET=1`).
- 2026-12-20 `nix develop -c ./scripts/check.sh` passes.

## Result

Both parts done; every other M61 task's headline now has a budget. Full tables and commands:
[PERFORMANCE.md Run 29 and Budgets](../PERFORMANCE.md), [RAM.md Run 21](../RAM.md).

| Metric | Before | After | Change |
|---|---:|---:|---:|
| Web wasm, raw | 45.04 MB | **24.92 MB** | -45% |
| Web wasm, brotli -q 11 | 9.57 MB | **7.16 MB** | -25% |
| Web cold load, 10 Mbit/s, ready | 9,090 ms | **6,619 ms** | -27% |
| Web cold / warm ready, loopback | 366 / 274 ms | 334 / 185 ms | -9% / -32% |
| Web renderer `RssAnon`, cold | 315 MB | **206 MB** | -35% |
| Web pointer-move script time (400 moves) | 279 ms | 317 ms | +14% |
| Desktop start, `RssAnon`, CPU, wake-ups | 37 ms, 9.3 MB, 50 ms, 6 /s | the same | none (code unchanged) |

Files: `scripts/build-web.sh` (names off, opt-level `z` for the browser), `scripts/budget.sh` (new), `scripts/check.sh`
(`size`), README (web build line), docs. No dependency, pin, vendored crate, toolchain or `unsafe` changed; `Cargo.toml` is untouched.

Rejected, with the number: `wasm-opt` -O2/-Oz (smaller on disk, +1.4% and +1.7% brotli, needs a dev-shell tool); opt-level `s`
(3.9 MB larger than `z` for 5% less pointer-move time).

Limits: Chromium only (no Firefox here); load is "run() returned" and the app's graphics-up line, not a painted pixel (a headless
canvas screenshot is blank for every variant); software WebGPU, not a real GPU; typing and the Garden in the browser were not
measured at `z`; the speed budgets (`probes`, `perf`) are a manual pre-release step, and the 50,000-note Garden, 50,000-shape
drawing, calendar, first-index and PDF numbers have recorded values but no script. Not run: the LLM pass of `/graphify . --update`
(the code graph was updated). Next: the Then-list in PLAN (M59-002), or M61-017 onward for the misses.
