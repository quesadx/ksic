---
id: M61-002
title: The daily-use paths: editor, vault index and search, tree, tabs and windows
phase: M61
status: done
depends_on: [M59-001]
branch: task/M61-002-daily-use-paths
---

## Goal

Everything touched every minute of use: typing and Live Preview, opening and searching a vault, the sidebar tree, tabs, split panes and windows. ULTRA, not tuning (see AGENTS.md "Main focus"): each part below is measured before
and after and held to a budget.

## How to run this task

One session, parts in the order below. Each part is finished (measured, optimised or
ruled out with its numbers) before the next starts. A part that runs long is not a reason
to hold the merge: record where it stopped and file the rest as a new `todo` task. If a
budget cannot be met in the current stack, measure a prototype and write a `proposed` ADR
for the user's sign-off instead of closing it.

## Parts

### 1. Editor: open, typing, scroll, Live Preview, find (was M61-002)

Opening a note, one typed character, scrolling and Live Preview repaint in notes from 20 KB to several MB, and `ctrl-f` over a large note.

**Context.** Runs 10 to 13, M51-001, M51-002, M52-001 to M52-003, `vendor/zorite-editor/PATCH.md`. Today a 1 MB note is 7.7 ms steady and 35 ms per keystroke.

**Work.**

- Profile the 1 MB and 10 MB cases (parse, shaping, layout, paint) and the Live Preview providers. Targets are keystroke and open time, then the memory per row. Any change to the vendored editor updates its `PATCH.md`.

### 2. Vault open, index and search at 5,000 and 50,000 notes (was M61-003)

Opening a vault, the first and incremental index, the file watcher, full-text and substring search, the quick switcher and the command palette.

**Context.** Run 1 to 5 data benchmarks (M8-008 fixture), `app-core` index, `app-runtime` watcher, `nucleo-matcher`. The vault must stay readable without the database.

**Work.**

- Extend the fixture to 50,000 notes, measure each stage (walk, parse, FTS write, first query, switcher keystroke), and fix the slowest. Keep the index disposable and every write atomic.

### 3. Sidebar tree, tabs, split panes and tear-off windows (was M61-004)

The vault tree with 5,000 and 50,000 entries (scroll, expand, drag), tab switching and restore, split pane open and drag, and tear-off windows.

**Context.** M44-001, M48-001, M49-001, M50-001, M50-002 (split tear-off and swap motion belongs here), `tree.rs`, `tabs.rs`, `strip.rs`, `split.rs`.

**Work.**

- Measure frame time while scrolling and dragging, tab switch cost with many tabs, and workspace save cost. Virtualise or cache what grows with the vault; motion stays on `motion.rs`.

## Common scope

In:

- Measure first with the PERFORMANCE.md method (release build, median of 5, host and versions noted) and the harness from [M59-001](M59-001-head-to-head-performance.md); record the starting numbers.
- Set a budget per metric: beat today's number by a stated margin, or give the reason it cannot be (no competitor benchmarks, M59-001).
- Optimise one change at a time, re-measuring each; keep only what the numbers support.
- A new PERFORMANCE.md run per part (and the README table if a headline moves).

Out: Features, behaviour, data formats and the non-negotiables do not change: no `unsafe`, atomic writes, `app_core::fs` only, wasm-safe paths, no new dependency without a reason, no pin or vendored-crate change without its decision record and `PATCH.md`.

## Acceptance criteria

- [x] For every part: before and after numbers in a PERFORMANCE.md run (host, versions, median of 5): Run 26
      (part 1 and the editor rows of RAM.md Run 18; part 2 A/B/A/B at 5,000, one run each at 50,000; part 3 at 5,000 and 50,000).
- [ ] Every metric meets its budget, or the log says what was tried and why no more is possible. **Partly.**
      Part 2 beats today's number for the first index (about -50% at 5,000, -30% at 50,000), the empty-db rescan
      (-45% at 50,000), the no-change rescan (-28%) and the watcher batch (-50%); search is unchanged (the one
      idea tried was slower). Part 1 did not move (the one kept change is 1.3% of a 1 MB keystroke) and part 3
      changed no behaviour; what is left is real and filed, not ruled impossible (M61-020 to M61-023).
- [x] No other surface regresses beyond noise; start, idle `RssAnon`, idle CPU and wake-ups are re-checked
      (A/B of `main` against this branch, fat LTO, six alternated rounds: 36.0 against 36.8 ms, 9.3 MB, 50 ms CPU, 6 wake-ups a second).
- [x] Unfinished or newly found slow cases each have their own `todo` task: [M61-020](M61-020-incremental-shaping.md),
      [M61-021](M61-021-vault-walk-off-the-ui-thread.md), [M61-022](M61-022-first-index-at-50k.md),
      [M61-023](M61-023-many-open-tabs.md); **M50-002 was not started** and stays `todo`.
- [x] `./scripts/check.sh` passes.

## Verification

```
nix develop -c ./scripts/perf.sh 5
KSIC_BENCH_NOTES=5000,50000 cargo test --release -p app-core --test index_bench -- --ignored --nocapture
KSIC_BENCH_SIZES=20000,200000,1000000,10000000 cargo test --release -p app-ui --lib typing_frame_cost -- --ignored --nocapture
KSIC_BENCH_NOTES=5000,50000 cargo test --release -p app-ui --lib tree_scale_cost -- --ignored --nocapture --test-threads=1
nix develop -c ./scripts/check.sh
```

## Log

- 2026-12-19 agent: started on `task/M61-002-daily-use-paths`. Baselines first: the editor probes at 20 KB to
  10 MB on both fixtures, a new `app-core/tests/index_bench.rs` (5,000 and 50,000 generated notes) and a new
  `shell/tests/tree_perf.rs`. `perf` is blocked (`perf_event_paranoid=2`), so callgrind and timing marks.
- 2026-12-19 agent: part 2. Timing marks inside `insert_note` found that `INSERT OR REPLACE INTO frontmatter`
  was 3.7 s of a 5.8 s first index at 5,000 notes (740 us a note, foreign keys on). Replaced by an upsert.
  Also a lazy `Resolver`, a one-query prefetch of the indexed rows for whole-vault passes, binary search
  instead of sets in `rescan` and `sync_paths`.
- 2026-12-19 agent: two-phase search (rank without `snippet()`, then snippet per winner) looked 2x better in
  an isolated CTE experiment and was 3x slower in the bench (substring 4.3 -> 14.5 ms); reverted, numbers in Run 26.
- 2026-12-19 agent: part 1. Callgrind of one keystroke: flat, no function over 15%. Two `contains` guards
  read -7% on wall time and +1.6% on instructions; reverted as noise (`vendor/zorite-editor` unchanged, so its
  `PATCH.md` is too). Kept `WordCount` ASCII path (0.76 -> 0.39 ms at 1 MB, measured with a microbench).
  Instruction share overstated it 6x: callgrind said 8%, the wall time is 1.3%.
- 2026-12-19 agent: part 3: the tree and the workspace save are already cheap; the UI-thread vault walk
  (41.8 ms reload, 53 ms open at 50,000 notes) and the 30-tab frame (+1.3 ms) are filed. `scripts/perf.sh 5`
  first read 47 ms for this branch (host load from the desktop's Electron GPU process); the A/B against a
  build of `main` read 36.0 against 36.8 ms.
- 2026-12-19 agent: `check.sh` first failed on formatting of the two new probe files and on the D-0058 file
  seam (`std::fs` in the bench); fixed with `cargo fmt` and `app_core::fs`.

## Result

**Part 2 shipped; parts 1 and 3 measured, with one 1.3% change and the rest filed.** PERFORMANCE.md Run 26,
RAM.md Run 18.

| Metric | Before | After | Change |
|---|---:|---:|---:|
| First index, 5,000 notes (A/B, 2 runs each) | 10.5 / 7.1 s | 4.7 / 3.8 s | about -50% |
| First index, 50,000 notes | 97 s | 67 s | -30% |
| Rescan of an empty index, 50,000 | 92.9 s | 54.0 s | -42% |
| No-change rescan (every start), 5,000 / 50,000 | 22 / 226 ms | 15-16 / 162 ms | -28% / -28% |
| Watcher batch (`sync_paths`, every save), 5,000 / 50,000 | 6.2 / 67 ms | 3.3 / 34 ms | -47% / -49% |
| Search (word, substring, two words) | 1.2-20 ms / 8.6-101 ms | unchanged | none |
| 1 MB keystroke, steady frame, open (editor) | 30.7 / 7.4 / 35 ms | 30.6 / 7.4 / 36 ms | none |
| Tree frame, 50,500 rows; 30-tab frame | 1.2 ms; 2.2 ms | unchanged | none |
| Start / `RssAnon` / CPU 6 s / wake-ups (A/B vs `main`) | 36.0 ms / 9.3 MB / 50 ms / 6 | 36.8 ms / 9.3 MB / 50 ms / 6 | within noise |

Files: `app-core/src/index.rs` (frontmatter upsert, lazy `Resolver` as a `HashMap`, bulk row read in `apply`,
binary-search membership in `rescan` and `sync_paths`, two new tests), `app-ui/src/shell/mod.rs`
(`WordCount` ASCII path), `app-ui/src/shell/tree.rs` (`TreeRows::len`), and three ignored probes:
`app-core/tests/index_bench.rs`, `app-ui/src/shell/tests/tree_perf.rs`, `KSIC_BENCH_KEYS` in `open_perf.rs`.

Budgets not met, honestly: the first index of 50,000 notes is still 67 s (2x worse than linear), the editor
keystroke and frame grow linearly with the note (1 MB: 30 ms and 7 ms; 10 MB: 297 and 67 ms), and
`reload_tree` blocks the UI thread for 42 ms at 50,000 notes. Each has a measured cause and a task. Tried and
rejected with numbers are in Run 26: two-phase search, FTS pragmas, batched commits, the editor guards.
**M50-002 was not started** (a motion feature, not a measurement); it is still `todo` and still listed in
PLAN. No ADR was needed: every lever found is inside the current stack. Next: M61-005.
