# ksic — performance log

Append-only record of measured performance work, the newest runs first (Run 32 is the
latest). Earlier run entries are kept below. Each run starts by re-measuring, verifies
ideas against the current code, and never deletes an entry. A run that moves a headline
number updates the README's Performance table too.

## Environment

- NixOS Linux 7.3.6-zen1, x86_64, AMD Ryzen 5 7530U (6 cores / 12 threads), 14 GB RAM.
- Rust 1.100.0, edition 2024.
- UI: GPUI through `gpui-kit` 0.13.0 (`gpui-pre` 0.3.16), `gpui-base` 0.13.0.
- Data benchmarks: release, warm page cache, medians of 5, fixture
  `/tmp/ksic-bench/vault` from M8-008 (5,000 notes, 50 folders, 20 MB, 10,000 tasks).
- UI frame benchmarks: the headless `#[gpui_kit::test]` harness (test profile), medians
  of 100 frames over 400 notes with 25 tasks each (10,000 task rows). Run 2 also used
  one-off probes: the same harness for the agenda, and a release full-frame probe over
  a 1 MB note. One-off probes are not kept in the tree.
- Memory (Run 4): release `app-ui` under X11 with clean `XDG_*` directories, reading
  `RssAnon` from `/proc/<pid>/status` after startup settles, then after the action
  (preview, pane switch or note open). These are single-host measurements, not medians;
  the differences are far above the ~1 MB run-to-run spread. X11 key injection loses a
  first key now and then, so a run is only accepted once the UI change is visible.

## Budgets (M61-011)

Each headline metric has a budget: the value measured when it was set plus a margin for noise, so a pass means
"not worse than the recorded win". `scripts/budget.sh` checks them and exits 1 when one is over. A budget moves only in a
task that records the new measurement here; never raise one to make a change pass. `size` runs in `check.sh` (it is
deterministic and skips an artifact that is not built); `probes` and `perf` need a release build, a GPU and sway, so they
are a manual pre-release step: every release task runs `scripts/budget.sh all` and records the output (PLAN.md,
"How work is done").

| Metric | Budget | Measured (Run, date) | Margin | Checked by |
|---|---:|---:|---|---|
| Launch to first frame, 5-note vault | 45 ms | 37 ms (Run 24, re-run in Run 29) | +22% | `budget.sh perf` (median of 5) |
| Idle `RssAnon` | 10.0 MB | 9.3 MB | +7% | `budget.sh perf` |
| CPU, first 6 s | 65 ms | 50 ms | +30% | `budget.sh perf` |
| Idle wake-ups | 7 /s | 6 /s | +1 | `budget.sh perf` |
| Stripped desktop binary | 58.5 MB | 57.4 MB | +2% | `budget.sh size` (in `check.sh`) |
| Keystroke, 20 KB note (edit + frame) | 1.8 ms | 1.42-1.43 ms | +25% | `budget.sh probes` |
| Keystroke, 200 KB note (edit + frame) | 8.0 ms | 6.67-6.77 ms | +19% | `budget.sh probes` |
| Garden carry one cell + frame, 5,000 notes | 4.0 ms | 3.03-3.25 ms | +23% | `budget.sh probes` |
| Web wasm, raw | 26.0 MB | 24.92 MB | +4% | `budget.sh size` |
| Web wasm, brotli -q 11 | 7.6 MB | 7.16 MB | +6% | `budget.sh size` |
| Web JS glue, raw | 190 KB | 174 KB | +9% | `budget.sh size` |

The probes row numbers are the release profile with LTO off and 16 codegen units (the shipped fat-LTO numbers in the
README are about 25% lower: 1.1 and 4.8 ms); the budget is against what the script measures. The three probe values
were read in three runs, spread under 2%.

Surfaces with a recorded budget that has no script yet (they need a vault fixture a script would have to build): the
50,000-note Garden carry (25 ms, not met, M61-028), a 50,000-shape drawing frame (40 ms, not met, M61-029), the calendar
load and reminder poll (Run 27: 10 and 4 ms at 330 files), the first index (Run 26) and the PDF open (Run 28). Their
probes stay `#[ignore]`d in the tree; the commands are in their runs.

## Run 33 - 2026-12-23 (task M66-004): the Garden in flat fills, with bloom and cloud shadows, is cheaper

Host as Run 24 (shared with a browser and other apps; load average 2.4 to 5.9 during the A/B rounds). The Garden
lost its lit copies (a head is two fills, not three), its two-tone leaves (one path per age bucket, not two), its
halo rings (one shadow layer, not two) and the trees' lit patches, and gained a GPU-blurred glow behind every fresh
head of 5.4 px and up and the clouds' shadows (a few dozen blurred puffs over the pane at most, only while the wind
moves). `garden_scale_cost` now pins the hour to noon: it read the clock, so its light (and now its bloom and
clouds) depended on when it ran. Headless probe, release test profile (LTO off, 16 codegen units),
`MALLOC_ARENA_MAX=1`, 5,000 notes in 100 folders, one process per run, medians of 5. "Before" is 84fb462 (the task's
parent plus the pinned hour), "after" d9fb5f2; first the two sequentially on a quiet host, then both alternating in
two rounds of 5 (for the zoomed-out windy row, which the first pair did not have):

```
KSIC_BENCH_NOTES=5000 KSIC_BENCH_FOLDERS=100 MALLOC_ARENA_MAX=1 <test binary> garden_scale_cost --ignored --nocapture --test-threads=1
```

| Garden, 5,000 notes, noon | Before | After | Change |
|---|---:|---:|---:|
| Idle frame (bloom on fresh heads) | 1.592 ms | **1.509 ms** | -5% |
| Pan step + frame | 1.592 ms | 1.508 ms | -5% |
| Windy frame (wind 0.6: sway, bloom and clouds) | 1.595 ms | **1.513 ms** | -5% |
| Zoomed-out frame (the whole world in view) | 2.252 ms | 2.092 ms | -7% |
| Zoomed-out windy frame (alternating rounds 1 and 2) | 2.381 / 2.751 ms | 2.130 / 2.553 ms | -11% / -7% |
| Zoom step + frame | 1.873 ms | 1.803 ms | -4% |
| First frame after a load | 1.948 ms | 1.796 ms | -8% |
| Carry one cell + frame (layout-bound) | 2.944 ms | 2.918 ms | noise |
| Home frame (the shell alone) | 1.038 ms | 1.048 ms | noise |
| `RssAnon` after the first open / reload peak | 14,912 / 17,380 KiB | 14,912 / 17,380 KiB | none |

The headless harness builds the scene and does not render it, so it cannot see what the blurred shapes cost the GPU.
Measured on the real app instead, release builds of both commits (LTO off), the Garden in front at noon with the
wind on (20 frames a second), dark theme, 1920x1080 at 150%, under a private Xephyr, where Vulkan runs on llvmpipe and
every pixel of the blur is CPU work (a pessimistic setup), `utime + stime` over 6 s after 3 s to settle, before and
after alternating, 5 rounds: **12.48 -> 11.89 s of CPU per 6 s (-4.7%)**, raw before 12.61 12.40 12.40 12.48 13.12,
after 11.82 11.75 11.96 11.89 12.13. The shapes the flat marks dropped cost more to raster than the glows and clouds
cost to blur. Not measured: a real GPU, where both are a fraction of this.

Start, idle `RssAnon`, idle CPU and wake-ups were not re-measured: the change adds no timer, thread or cache (the
clouds ride the wind's existing 20-frame loop), and the Garden is never on the first frame. Stripped desktop binary
(fat LTO): 57.45 MB, budget 58.5.

## Run 32 - 2026-12-23 (task M61-017): a big note's steady frame stops rebuilding every row

Host as Run 24 (shared with other agents' builds during the run, so before and after were interleaved).
Headless `#[gpui_kit::test]` probes, release test profile (LTO off), `MALLOC_ARENA_MAX=1`, no `GLIBC_TUNABLES`;
`main` 954eb62 in a second worktree (`codename-sic-m17base`, same probe file) against this branch, A and B
alternating, 5 rounds, medians (min-max):

```
KSIC_BENCH_SIZES=20000,200000,1000000 <test binary> --ignored --exact shell::tests::open_perf::open_note_cost --nocapture
KSIC_BENCH_SIZES=20000,200000,1000000 <test binary> --ignored --exact shell::tests::open_perf::typing_frame_cost --nocapture
```

| Mixed-Markdown note | Before | After | Change |
|---|---:|---:|---:|
| 1 MB, steady frame | 6.70 ms (6.60-6.79) | **0.77 ms** (0.76-0.79) | **-88%** |
| 1 MB, keystroke (edit and frame) | 23.8 ms (23.4-24.0) | **20.2 ms** (19.7-20.8) | -15% |
| 1 MB, load and editor | 30.8 ms (27.9-34.5) | 25.9 ms (25.0-27.0) | -16% |
| 1 MB, first frame | 28.3 ms (27.8-28.9) | 26.0 ms (25.9-26.9) | -8% |
| 200 KB, steady frame | 1.34 ms (1.32-1.47) | **0.69 ms** (0.68-0.72) | -48% |
| 200 KB, keystroke | 4.76 ms (4.68-5.02) | **4.28 ms** (4.20-4.54) | -10% |
| 200 KB, load and editor / first frame | 7.42 / 5.52 ms | 6.65 / 5.59 ms | -10% / noise |
| 20 KB, steady frame / keystroke | 0.70 / 1.07 ms | 0.62 / 1.01 ms | -11% / -5% |

`scripts/budget.sh probes` (LTO off, 16 codegen units): keystroke 20 KB 1.38 ms, 200 KB 6.26 ms (Run 31: 1.46 /
6.84), Garden carry 3.05 ms; every budget met. `scripts/perf.sh 5` (fat LTO): 38 ms to first frame (raw 68 37 37 38
42), `RssAnon` 9.3 MB, 77.4 MB resident, 21 threads, CPU in the first 6 s 60 ms (budget 65; Run 25 noted the same
50/60 spread), 6 wake-ups a second: idle does not open a note and did not move.

Where it went (timing marks inside the editor's element, one-off, removed; `perf` cannot open events on this host
even for `cpu-clock:u`): a 1 MB steady frame spent 1,190 us unpacking the cached shaping into dense rows, 420 us in
the measure's row-top walk, 1,520 us in prepaint (row tops again and hitbox and hover loops over all 66,000 rows,
the heading loop reading each row's source), 420 us in paint's row walk (list guides before the cull) and 320 us
building the commit's per-row vectors. After: about 40 us in all. Two changes in `vendor/zorite-editor`
(`PATCH.md`, "Shared frame, visible-row walks"), each measured on top of the one before (1 MB steady, one run of
20 frames): a shared `Frame` behind `Rc`s 6.15 -> 2.36 ms; hitbox, hover and paint loops over the visible band
only 2.36 -> 0.63 ms. heaptrack (difference of 10 and 210 steady frames, allocation calls per frame): the
editor's reuse path and measure made 19 calls per frame (one per row-sized vector), now 0; the remaining
editor-side calls are per element, not per row (link scan of the visible rows: 8).

The keystroke gains less: an edit still shapes every row (`shape_document`), the next task
([M61-020](tasks/M61-020-incremental-shaping.md)). Static glibc thresholds (RAM.md Run 22) were tried again and
still cost that keystroke 65%.

## Run 31 - 2026-12-20 (task M63-006): 0.1.6-preview re-measured

Same host and method as Run 30: `scripts/budget.sh all 5` on the fat-LTO release build of the version-bumped branch (rust 1.100.0,
`gpui-kit` 0.13.0), private headless sway, medians of 5. The release adds Calendar work (end dates, span bars, measured month
rows) and a top-bar change; nothing touched startup, a timer, a thread or an allocation on the first frame.

| | 0.1.5-preview (Run 30) | 0.1.6-preview | Budget |
|---|---:|---:|---:|
| Launch to first frame | 37 ms | **37 ms** | 45 |
| `RssAnon` | 9.3 MB | **9.3 MB** | 10.0 |
| Total resident | 77.4 MB | 77.3 MB | |
| Threads | 21 | 21 | |
| CPU, first 6 s | 50 ms | 50 ms | 65 |
| Idle wake-ups | 6 /s | 6 /s | 7 |
| Stripped binary | 57.4 MB | 57.47 MB | 58.5 |
| Keystroke 20 KB / 200 KB (LTO off) | 1.44 / 7.03 ms | 1.46 / 6.84 ms | 1.8 / 8.0 |
| Garden carry, 5,000 notes (LTO off) | 3.32 ms | 3.02 ms | 4.0 |
| Web wasm raw / brotli | 24.92 / 7.16 MB | 24.92 / 7.16 MB | 26.0 / 7.6 |

Every budget is met and nothing moved beyond noise. Not measured: the Calendar's own cost with many events (the month grid
now builds one slot list per week row; it is the same O(events in view) as before, and the 330-file calendar still loads in the
background as in Run 27). The wind floor (M62-003) is covered in that task's log.

## Run 30 - 2026-12-20 (task M62-001): 0.1.5-preview re-measured

Same host and method as Run 22: `scripts/budget.sh all 5` on the fat-LTO release build of the version-bumped branch (rust 1.100.0,
`gpui-kit` 0.13.0), private headless sway, medians of 5.

| | 0.1.4-preview (Run 22) | 0.1.5-preview | Budget |
|---|---:|---:|---:|
| Launch to first frame | 61 ms | **37 ms** | 45 |
| `RssAnon` | 9.9 MB | **9.3 MB** | 10.0 |
| Total resident | | 77.4 MB | |
| Threads | | 21 | |
| CPU, first 6 s | | 50 ms | 65 |
| Idle wake-ups | 6 /s | 6 /s | 7 |
| Stripped binary | | 57.4 MB | 58.5 |
| Keystroke 20 KB / 200 KB (LTO off) | | 1.44 / 7.03 ms | 1.8 / 8.0 |
| Garden carry, 5,000 notes (LTO off) | | 3.32 ms | 4.0 |
| Web wasm raw / brotli | | 24.92 / 7.16 MB | 26.0 / 7.6 |

The README table already carried these values (Run 24); nothing moved. Two script bugs found by this run and fixed in the
release commit: `probes` exported the LTO-off cargo settings, so the `perf` step that follows rebuilt the app unoptimised
(69.4 MB binary, 40 ms start, 9.5 MB, 60 ms CPU; the `size` budget correctly said OVER), and `all` measured the binary
before `perf.sh` built it. The settings are now per command and `size` runs last.

## Run 29 - 2026-12-20 (task M61-011): the web bundle, and the budgets

Host: NixOS Linux 7.3.6-zen1, Ryzen 5 7530U (12 threads), 14 GB, Rust 1.100.0, wasm-bindgen 0.2.130, Chromium 158.0.8127.88
(Firefox is not installed here, so it was not measured). Bundle sizes are exact. Load figures come from a one-off Chromium
probe kept out of the tree (headless, `--enable-unsafe-swiftshader`, a local server answering brotli -q 9 with
`Cache-Control: max-age=3600`, DevTools protocol): **cold** is a fresh profile, **warm** is the second load in the same
profile (HTTP cache plus V8's code cache); medians of 5. "Ready" is `run()` returned and the `<canvas>` exists (the text is
in a canvas, so the page cannot tell more); "graphics up" is the app's own `Browser graphics initialized` console line, the
nearest thing to a first frame. A headless screenshot of the WebGPU canvas is blank in this setup for every variant, so no
pixel was compared: equivalence is the same 44 console lines and the same error count (the favicon 404) from each build,
after 400 pointer moves. "Throttled" is the DevTools network emulation at 10 Mbit/s and 20 ms. Memory is the renderer's
`RssAnon`. "Pointer moves" is the renderer's `ScriptDuration` for 400 `mouseMoved` events 16 ms apart (wasm on the main
thread; the GPU is another process). A cold release build is 8 min 39 s at opt-level 3, 5 min 45 s at `z`.

```
scripts/build-web.sh --release         # after: opt-level z, no name section
node webload.mjs <dir> 5 [kbps]        # the probe (not in the tree)
```

Where the 45.0 MB of the opt-level 3 bundle went (twiggy, by crate; the names section made this possible and is what the
release bundle no longer ships): the function-name section 6.09 MB (13.5%), `.rodata` 7.85 MB (17.4%; our own assets are about
1 MB of it: four IBM Plex faces 0.85 MB, the themes 18 KB, the sample vault), and code 30.97 MB, of which gpui 3.90, core 3.04,
`app_ui` 2.52, gpui_base 1.90, gpui_component 1.33, naga 1.05, alloc 0.82, read_fonts 0.73, harfrust 0.66, wgpu_core 0.64,
skrifa 0.56, hashbrown 0.50, zorite_editor 0.49, hayro_syntax 0.49, regex_automata 0.46, zune_jpeg 0.46 MB. The icons are
7.3 MB on disk in 1,830 files, fetched one by one on demand, so not in the first load.

| Bundle | wasm raw | gzip -9 | brotli -q 11 | wire (brotli -q 9) |
|---|---:|---:|---:|---:|
| Before: opt-level 3, names kept (36.4 MB in M34-004) | 45.04 MB | 14.52 MB | 9.57 MB | 11.10 MB |
| Names and producers sections removed | 38.95 MB | 13.62 MB | 9.15 MB | |
| + opt-level `s` | 28.81 MB | 10.92 MB | 7.77 MB | 8.82 MB |
| **+ opt-level `z` (kept)** | **24.92 MB** | **9.66 MB** | **7.16 MB** | **8.03 MB** |

| Load, Chromium (median of 5) | before | names off | `s` | `z` (kept) |
|---|---:|---:|---:|---:|
| Cold, ready, loopback | 366 ms | 363 ms | 342 ms | **334 ms** |
| Cold, graphics up, loopback | 462 ms | 455 ms | 446 ms | **428 ms** |
| Warm, ready | 274 ms | 248 ms | 205 ms | **185 ms** |
| Warm, graphics up | 301 ms | 273 ms | 224 ms | **193 ms** |
| **Cold, ready, 10 Mbit/s** | 9,090 ms | 8,725 ms | 7,256 ms | **6,619 ms** (-27%) |
| Renderer `RssAnon`, cold / warm | 315 / 235 MB | 297 / 228 MB | 264 / 214 MB | **206 / 222 MB** |
| Pointer moves, 400 (script ms) | 279 | 280 | 292 | 317 (+14%) |

What was kept: `--remove-name-section --remove-producers-section` on `wasm-bindgen` for release (a wasm panic then names
`wasm-function[N]` in the console; dev builds keep the names), and `opt-level="z"` for the web build only, set in
`scripts/build-web.sh` with `--config`, so the desktop release stays at 3 and `Cargo.toml` is unchanged. The cost is one
number: the main thread spends 14% more per pointer move (0.80 ms against 0.70 ms), well inside a frame; typing and the
Garden in the browser were not measured, and the web build is a demo. No `unsafe`, dependency, pin or vendored crate changed.

Tried and rejected, with the number: **`wasm-opt`** (binaryen 133, not in the dev shell, so it would need an addition there):
-O2 on the opt-level 3 bundle is 37.2 MB raw but 9.27 MB brotli (+1.4% over just stripping the names, 9.15), and -Oz on the
`z` bundle is 22.4 MB raw but 7.28 MB brotli (+1.7% over 7.16): it shrinks the file on disk and grows what travels, and
takes 21 to 42 s. **`opt-level="s"`** is 3.9 MB raw and 0.6 MB brotli larger than `z` for 5% less pointer-move time; `z` kept
because the goal is load and memory.

Not done, filed: the 6.8 MB of `.rodata` that is not ours (syntect grammars, Unicode and font tables in the pinned
dependencies) and the 31 MB of code behind it need a feature cut in `gpui-kit`, a stack change that needs a decision record
([M61-031](tasks/M61-031-web-bundle-dependency-weight.md)). Firefox and the real-GPU load were not measured.

### The gate

`scripts/budget.sh` (above). Re-check, `scripts/budget.sh all` on this branch, desktop code unchanged since Run 28:

| Check | Value | Budget |
|---|---:|---:|
| Launch to first frame | 37 ms | 45 |
| `RssAnon` | 9.3 MB | 10.0 |
| CPU, first 6 s | 50 ms | 65 |
| Wake-ups | 6 /s | 7 |
| Stripped binary | 57.4 MB | 58.5 |
| Keystroke 20 KB / 200 KB | 1.43 / 6.67 ms | 1.8 / 8.0 |
| Garden carry, 5,000 notes | 3.25 ms | 4.0 |

The gate fails as intended: `WASM_RAW_BUDGET=1 scripts/budget.sh size` prints `OVER` and exits 1.

## Run 28 - 2026-12-20 (task M61-006): the Garden, big drawings and the PDF viewer

Host: NixOS Linux 7.3.6-zen1, Ryzen 5 7530U (12 threads), 14 GB, NVMe ext4, Rust 1.100.0, `gpui-kit` 0.13.0. Probes in
release with LTO off and 16 codegen units (`CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16`),
`MALLOC_ARENA_MAX=1`, one fresh process per size so `RssAnon` rows are first-load figures; frames are the headless
`#[gpui_kit::test]` harness (element tree, layout and paint into a scene, not the GPU), and its scheduler runs
background work inline, so "load" and "until up" figures are the sum of the work, not a UI-thread freeze (each row
says which thread the work is on in the app). "Before" is a worktree of `0590d5b` (the task's parent) with only the
probe files copied in, built the same way into the same target directory; "after" is this branch. Garden: medians
of 5 processes at 5,000 notes and 3 at 50,000, the phase probe a median of 5 inside one process; drawings and PDF:
medians of 3 processes. `perf` is not installed here (and `perf_event_paranoid` is 2), so every cost below was found
with timing marks and counters, and the marks are not in the tree.

### Part 1: the Garden (takes over M37-011 and M37-013)

New ignored probes: `garden_scale_cost` (`app-ui/src/shell/tests/garden_perf.rs`: open, frames, zoom, wind, Arrange pick up,
carry, drop, `RssAnon`) and `garden_load_phases` now takes the size (`garden.rs`, tests). Fixture: notes
`f{i % folders}/n{i}.md` with two links each and up to 3 KB of text; 5,000 notes in 100 folders, 50,000 in 100 folders
(500 notes a bed) and 50,000 in 1,000 folders (50 a bed).

```
KSIC_BENCH_NOTES=50000 KSIC_BENCH_FOLDERS=1000 cargo test --release -p app-ui --lib garden_load_phases -- --ignored --nocapture --test-threads=1
KSIC_BENCH_NOTES=50000 KSIC_BENCH_FOLDERS=100 cargo test --release -p app-ui --lib garden_scale_cost -- --ignored --nocapture --test-threads=1
```

| Metric (before -> after) | 5,000 notes, 100 folders | 50,000 notes, 100 folders | 50,000 notes, 1,000 folders |
|---|---:|---:|---:|
| First layout, `Layout::compute` (background thread) | 29.4 -> **5.6 ms** | 1,110 -> **58.0 ms** | 6,352 -> **80.0 ms** |
| `Garden::build` (background thread) | 11.7 -> 5.2 ms | 143.9 -> 66.9 ms | 148.9 -> 71.3 ms |
| Whole load, index warm, world laid out (background) | 66.3 -> 36.4 ms | 1,472 -> 339 ms | 6,721 -> 374 ms |
| **Arrange: carry one cell, `Layout::compute`** | 9.58 -> **1.48 ms** | 769 -> **20.1 ms** | 812 -> **15.8 ms** |
| **Arrange: carry one cell + its frame (UI thread)** | 11.7 -> **3.09 ms** | 781 -> **25.4 ms** | 818 -> **21.4 ms** |
| Arrange: drop + frame | 11.9 -> 2.87 ms | 775 -> 25.0 ms | 815 -> 21.2 ms |
| Zoom step, `rescaled` | 0.415 -> 0.224 ms | 4.82 -> 2.66 ms | 5.49 -> 2.55 ms |
| Zoom step + frame | 2.15 -> 1.90 ms | 9.29 -> 6.27 ms | 8.62 -> 5.43 ms |
| Idle frame (pan step and wind step identical) | 1.63 -> 1.61 ms | 2.97 -> 2.59 ms | 1.87 -> 1.69 ms |
| Windy frame (wind 0.6) | 1.64 -> 1.62 ms | 2.89 -> 2.62 ms | 1.86 -> 1.71 ms |
| The shell alone (Home frame) | 1.04 ms | 1.03 ms | 1.04 ms |
| `RssAnon` after the first Garden open (index built, world kept; 13.1 MB with the vault open) | 16,292 -> **15,224 KiB** | 69,064 -> **47,344 KiB** | 78,360 -> **55,032 KiB** |
| `RssAnon` after a reload (two worlds at the peak) | | 92,584 -> 66,588 KiB | 109,336 -> 82,320 KiB |

**Where it went.** A carry saves every bed where it stands (`garden_grab`), so the cells are the cheap path; every step
still ran the whole `Layout::compute`, and what it spent was quadratic in the beds, the trees or the cells:

| Step, in the order kept (each measured on top of the one before) | first layout, 50,000 notes in 1,000 folders | carry step, same garden |
|---|---:|---:|
| before | 6,352 ms | 812 ms |
| `place`: the placed claims and reaches in bucket grids (`Grid`) | 3,267 ms | |
| a cheap hasher for the grids (SipHash was most of a cell test) | 2,502 ms | |
| `band` walks the annulus, not the square out to its edge (a band cost its distance squared: 848 ms of the 2.6 s) | | |
| the ring keeps a list of the cells not yet seen dead, not the whole ring | 2,129 ms | |
| the wood in grids (a tree against the beds, labels and trees near it) | 1,349 ms | 33 ms |
| a carry marks nothing when every bed is saved (8 of its 25 ms at 100 folders); the paint order sorted per bed | | 16 ms |
| a cell no bed at all can use (the smallest claim, the reach every bed has) leaves the ring for good | 103 ms | |
| the ring's maps on the cheap hasher | 84 ms | |
| kept out: a "last blocker first" hint in `free` | 5.62 -> 5.80 ms at 5,000 notes, 82.1 -> 83.1 ms at 50,000/1,000 without it | removed, no gain beyond noise |

Every one of these is exact. `a_band_is_the_same_cells_the_square_scan_found` (300 bands), `the_fast_placement_picks_the_cells_the_plain_search_does`
(the plain search kept in the tests, 30 random gardens, which also covers the dropped cells),
`the_gridded_wood_is_the_wood_every_tree_tested_against_all_would_grow` (the old wood kept in the tests, 24 gardens: it
fails round 9 when the beds' box loses its half-tile margin), `painter_order_is_the_one_sort_of_every_plant_by_bed_depth_then_standing`
and `a_bed_box_holds_every_plants_room_and_hit_finds_what_a_scan_of_all_plants_does` (4,000 random points a round; fails
when the diamond's extra width is left out) compare each with what it replaced.

**Memory.** `Garden::build` cloned every link's two strings into a `BTreeSet` (100,000 links at 50,000 notes), and each
plant held its file name and `created` date, which only ordered its bed. Pairs now borrow the edges' strings, sorted
(the order the adjacency was built in), and the name is the path's tail and the date rides beside the plant for the
sort only: **`RssAnon` after the first open -22 MB (-32%) at 50,000 notes**, `Garden::build` 144 -> 67 ms. Not split
between the two; the first-open peak is mostly the borrowed pairs.

**Wind, M37-011.** The windy frame is the dead-air frame (1.62 against 1.61 ms, 2.62 against 2.59), and the shell is 1.04
ms of every frame, so a windy day costs twenty such frames a second, about 3% of a core at 5,000 notes in this headless
estimate (GPU work not measured), and `Root` renders `Shell` uncached (Run 18), so a Garden entity cannot skip it.
M37-011 closed with the numbers. What the Garden itself paid per frame at 50,000 notes was a test for every plant;
a bed outside the pane is one test now (2.85 -> 2.59 ms). The zoomed-all-the-way-out frame, with every plant in the pane,
is 3.4 ms at 50,000 notes.

Not changed, with the number:

| Idea | Result | Why not |
|---|---|---|
| A cached Garden view (M37-011) | frame 1.6 ms, shell 1.04 ms | cannot skip `Shell::render`; closed |
| Slow the wind loop under 20 frames a second | | changes what is painted; not a measurement |
| Keep the wood across a carry step | wood 16 ms of a 25 ms step at 50,000 notes | the trees depend on the order the beds were grown in, so the result would differ from `grow_wood`; [M61-028](tasks/M61-028-garden-carry-wood.md) |
| `Spot` fields as `u32`, adjacency in one flat array | about 2 MB of 19 | small beside the borrowed pairs; not done |
| The first layout at 1,000 beds in the app | 80 ms on a background thread | not on the UI thread; no change needed |

### Part 2: big drawings

New ignored probe `drawing_scale_cost` (`app-ui/src/shell/tests/drawing_perf.rs`); fixtures from `app-draw`'s `write_fixtures`
(`DUMP_DIR=<dir> KSIC_BENCH_SHAPES=1000,10000,50000`; the grid of every element kind of Run 7, 378 KB, 3.9 MB and 20.2 MB of SVG).

```
KSIC_BENCH_DRAWINGS=/tmp/ksic-draw KSIC_BENCH_SHAPES=50000 cargo test --release -p app-ui --lib drawing_scale_cost -- --ignored --nocapture --test-threads=1
```

Each gesture is split into the editor's call and the frame after it. Medians of 3 processes (the same before and after unless two numbers are shown):

| | 1,000 shapes | 10,000 shapes | 50,000 shapes |
|---|---:|---:|---:|
| Open: read, parse, editor (`from_svg` alone: 2.0, 18.5, 94.5 ms) | 10 ms | 31 ms | 122 ms |
| First frame (fit; no tiles yet) | 4.2 ms | 27.9 ms | 137 ms |
| Tiles rendered (background jobs, 4 at a time) | 51 ms | 154 ms | 552 ms |
| Steady frame = pan step + frame | 1.34 ms | 1.56 ms | 3.66 ms |
| Zoom step 1.25x + frame (tiles of that level missing) | 1.85 ms | 1.95 ms | 35.9 ms |
| Drag one shape: editor / frame | 0.08 / 3.1 ms | 0.86 / 6.8 ms | 8 / 32 ms |
| Drag everything: editor / frame | 0.22 / 4.2 ms | 2.4 / 10.1 ms | 18 / 46 ms |
| Release the drag, frame | 7.5 ms | 27.6 ms | 131 ms |
| Undo, redo, frame | 7.2 ms | 27.6 ms | 133 ms |
| The frame once tiles are back | 2.2 ms | 3.0 ms | 7.8 ms |
| Export SVG (`to_svg_with`) | 2.1 ms | 21 ms | 102 ms |
| **Export PNG, call on the UI thread** | 675 -> **3.1 ms** | 1,068 -> **4.8 ms** | 2,458 -> **8.2 ms** |
| `RssAnon` added with the drawing open / after the edits / after the PNG | +20 / +24 / +28 MB | +34 / +48 / +70 MB | +89 / +164 / +292 MB |

**Kept.** (1) PNG, SVG and clipboard export no longer render on the UI thread: `to_svg_with`, the resvg render, the PNG
encode and the write of a file beside the drawing all happen on a background job (the scene is shared, not copied;
`Elements` clones are O(1)), and the window gets an "Exporting the drawing..." notice and then the result. The files'
names and the never-replace rule are unchanged (the write is the same `create_note_bytes` loop); the call returns in
3 to 8 ms where it held the window for 0.7 to 2.5 s. (2) Opening reads and parses (`from_svg`: 95 ms at 50,000
shapes, 19 ms at 10,000) on the background job that already read the file; the editor is built on the UI thread
from the result (about 2 us). A reload after an outside change and a tab restored at start still parse where they
read. Tests: the existing export tests wait for the job (and now assert the file is not written by the calling
thread), the open tests pass unchanged.

**Measured, not fixed** ([M61-029](tasks/M61-029-drawing-frames-without-tiles.md)). Editor calls are microseconds to a few ms;
the cost is every frame that has no tiles for the pane, about 2.7 us a visible shape: a drag disables tiles
(`allow_tiles = !editor.busy()`), and a release, an undo or a redo drops every tile until the new ones are rendered.
Tried and reverted, no change beyond noise (release frame 27.7 -> 27.5 ms at 10,000 shapes, 131 -> 125 at 50,000):
one spatial query per missing tile for the live set (the nested filter), a swatch fast path in `paint_element` that
skips the outline-only values, and the 400-outline budget for frames with no tiles. The design for the rest (tiles
baked without the selection, previous-level tiles under the live paint) is in the task; it is a feature with a
correctness test, not tuning.

### Part 3: the PDF viewer

New ignored probe `pdf_scale_cost` (`app-ui/src/shell/tests/pdf_perf.rs`) and `pdf_pipeline_timing` extended (`pdf.rs`);
`scripts/bench-pdf.py <dir>` writes the fixtures (standard library only, deterministic): `text500.pdf` (500 pages, 45 lines of
Helvetica a page, 1.9 MB), `slides200.pdf` (200 landscape slides with vector bars, 175 KB) and `images30.pdf` (30 scanned
A4 pages, 1240x1754 RGB Flate, 55.9 MB).

```
python3 scripts/bench-pdf.py /tmp/ksic-pdf
KSIC_BENCH_PDF=/tmp/ksic-pdf/images30.pdf cargo test --release -p app-ui --lib pdf_scale_cost -- --ignored --nocapture --test-threads=1
KSIC_BENCH_PDF=/tmp/ksic-pdf/images30.pdf cargo test --release -p app-ui --lib pdf_pipeline_timing -- --ignored --nocapture
```

| Metric (medians of 3 processes unless noted) | text500 | slides200 | images30 |
|---|---:|---:|---:|
| `Pdf::new` + every page's size (500 pages: 0.00 ms for the sizes) | 0.8 ms | 0.3 ms | 35.2 ms |
| Open to the first page on screen (read, parse, raster, inline) | 23 ms | 14 ms | 102 ms |
| One page at fit / at the zoom limit (40 MB raster) | 7.8 / 43 ms | 2.4 / 38 ms | 44 / 74 ms |
| Idle frame / scroll 1 px + frame | 0.79 / 0.79 ms | 0.81 / 0.80 ms | 0.80 / 0.78 ms |
| Page down until its pages are up (two pages, inline) / jump to the end | 15 / 15 ms | 7 / 7 ms | 42 / 42 ms |
| `RssAnon` with the first page up (5.8 MB before) | 19.4 MB | 10.8 MB | 70.7 MB |
| After a jump to the end / after reading the whole document | 68 / 88 MB | 54 / 78 MB | 142 / 152 MB |
| Cache after the read (cap 64 MB) | 58.9 MB | 66.4 MB | 58.9 MB |
| **Zoom to the limit (steps of 1.25x), then the visible pages up** | 7 steps, done | **before: never finishes** -> 7 steps, done | 7 steps, done |

**The one real find: a livelock in the page cache.** `slides200` never finished in the baseline: all 3 runs hit the
240-second limit (the first, with no limit, ran 39 minutes at 99% of a core before it was killed), always during
the zoom step to 381%. A page there is 4,215 x 2,371 px, 40 MB (the cap of 10 million pixels a page); two are on
screen, 80 MB, and the cache holds 64 MB. `PageCache::put` evicted the least recently used page whenever the total
passed the cap, the page it evicted was one on screen, and `settle_pdf_path` asks for any visible page missing at
its level, so each finished page evicted the other and a new job started: two threads rasterised 40 MB pages for as
long as the document was looked at (in the app, on background threads, so the window stays alive while the CPU does
not rest). It needs two big pages on screen at once: an A4 page at 400% is also 40 MB, so scrolling across the gap
between two pages of a zoomed-in PDF (or a deck past about 300%) is enough. Now a page on screen is never evicted
and replaces its own older level when the wanted level arrives; the cap yields to what is on screen (80 MB at 381%,
bounded by the pixel cap and the few pages a window shows). Test:
`pages_on_screen_stay_cached_over_the_byte_cap_and_replace_their_older_level` (three 32 MB pages on screen stay, the
page off screen goes first, the wanted level replaces the older one, the count cap holds). `shortcut: the page
cache's byte cap yields to the pages on screen, upgrade when a window can show more than a few pages of the zoom
limit's size`. Not measured: the app's own CPU while it loops (the harness shows that it never ends, not the
threads' share).

Not changed, with the number:

| Idea | Result | Why not |
|---|---|---|
| Parse and raster order, scale steps | the first page is 14 to 23 ms for text and slides, 102 ms for the 56 MB scan (read 56 MB, parse 35, raster 44) | one frame or two; no waiting is felt, so no tuning |
| 500 pages | sizes of every page 0.00 ms, layout is a vector | no cost to cut |
| Prefetch the next page | page down on images30 waits 42 ms (two pages inline, about one page in the app) | extra CPU and 10 MB a page of memory for a 44 ms wait |
| Fewer parallel jobs at the zoom limit | raster + take + swap holds 2 to 3 pages of 40 MB at the peak (`RssAnon` 191 MB on images30, cache 60 MB) | the glibc heap keeps it; D-0074 (`malloc_trim`) is the lever and waits for the user |
| The whole file held while the tab is hidden | 55.9 MB file = 56 MB of `RssAnon` (97 MB hidden, 41 MB of it heap) | needs a reload on show: [M61-030](tasks/M61-030-pdf-file-held-while-hidden.md) |

### Idle and start re-check

`scripts/perf.sh 5`, fat-LTO release, private headless sway; `KSIC_BIN` runs one binary at a time: `main` at `0590d5b`
(built in a worktree) and this branch, alternating, two rounds of 5 each. Nothing in this task touches the start path, a
timer or a thread.

| Binary | Launch to first frame | `RssAnon` | `RssFile` | CPU, first 6 s | Wake-ups | Threads | Stripped binary |
|---|---:|---:|---:|---:|---:|---:|---:|
| `main` (2 rounds) | 37 / 36 ms | 9.3 / 9.3 MB | 68.0 / 68.1 MB | 50 / 50 ms | 6 /s | 21 | 57.4 MB |
| this branch (2 rounds) | 37 / 37 ms | 9.3 / 9.3 MB | 67.4 / 67.8 MB | 50 / 50 ms | 6 /s | 21 | 57.4 MB |

Unstripped binary 66,829,320 -> 66,902,824 bytes (+73 KB, +0.11%; the probes are test-only code). No headline number
moved, so the README's Performance table is unchanged.

Commands: the probes above; `scripts/perf.sh 5` with `KSIC_BIN=<binary>`; `nix develop -c ./scripts/check.sh`.

## Run 27 - 2026-12-19 (task M61-005): the calendar, and every small surface

Host: NixOS Linux 7.3.6-zen1, Ryzen 5 7530U (12 threads), 14 GB, NVMe ext4, Rust 1.100.0, `gpui-kit` 0.13.0.
Probes in release with LTO off and 16 codegen units (`CARGO_PROFILE_RELEASE_LTO=off
CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16`), `MALLOC_ARENA_MAX=1`, one fresh process per fixture size so the
`RssAnon` rows are first-load figures. "Before" is a worktree of `5383e20` (the task's first commit) with the same
probe files copied in, built the same way; "after" is this branch. Medians of 5 unless noted.

### Part 1: calendar, recurrence, ICS and reminders

New ignored probes in `app-ui/src/shell/tests/calendar_perf.rs`, a deterministic fixture relative to today:
`KSIC_BENCH_EVENTS=N` writes N one-day files (all-day, UTC, TZID, floating; a fifth with an alarm) and N / 10 series
files (daily, `BYDAY` weekly, `BYMONTHDAY` monthly, yearly, `INTERVAL`/`COUNT`; every one with an `EXDATE`, a
category, a link, a vendor property and a quarter with an alarm; one in nine with a moved instance); the second
probe builds one `.ics` of N events, a fifth of them series.

```
KSIC_BENCH_EVENTS=300 cargo test --release -p app-ui --lib calendar_scale_cost -- --ignored --nocapture --test-threads=1
KSIC_BENCH_EVENTS=5000 cargo test --release -p app-ui --lib calendar_scale_cost -- --ignored --nocapture --test-threads=1
KSIC_BENCH_FILE_EVENTS=500,5000 cargo test --release -p app-ui --lib calendar_file_scale_cost -- --ignored --nocapture --test-threads=1
```

**Cause.** `CalendarFile::occurrences` expanded every open-ended series to calcard's 10,000-occurrence cap (a yearly
rule to the year 9999: 7,976 dates), and the two callers used a window of four years (the grid) or a minute (the
reminder poll). 229,024 occurrences were built to show 8,179 items at 330 files, and 3.8 million to show 159,471 at
5,500. The reminder thread did this every 30 seconds for every file, alarms or not. Behind it, each of the 160,000
items cloned five strings and a vector, and four per-frame answers (`event_count`, `categories`, `events_on`,
`next_per_event`) scanned or sorted all of them.

| Metric (median of 5) | 330 files before | after | 5,500 files before | after |
|---|---:|---:|---:|---:|
| `calendar_view::load` (background thread) | 276.9 ms | **10.2 ms** | 4.74 s | **200 ms** |
| `reminders::scan`, every 30 s | 276.1 ms | **4.0 ms** | 4.57 s | **69.4 ms** |
| Open the Calendar tab, load settled | 308 ms | **28.9 ms** | 4.81 s | **239 ms** |
| `RssAnon` after the first load (fresh process) | +5,460 KiB | **+816 KiB** | +71,536 KiB | **+13,680 KiB** |
| `events_on` one day (per cell, per frame) | 7.9 us | 0.11 us | 327 us | 0.37 us |
| `event_count` + `categories` (every frame) | 689 + 321 us | 0.02 + 0.02 us | 45.8 + 22.4 ms | 0.02 + 0.02 us |
| `next_per_event` (Events panel, picker) | 720 us | 293 us | 76.3 ms | 5.56 ms |
| First frame of the tab | 7.13 ms | 4.32 ms | 146 ms | 18.4 ms |
| Steady month frame (empty month: 1.26 ms) | 6.85 ms | **3.74 ms** | 111.6 ms | **17.1 ms** |
| Next month, with its frame | 10.1 ms | 7.3 ms | 120.8 ms | 25.4 ms |
| Next day, with its frame | 7.65 ms | 4.78 ms | 115.6 ms | 18.3 ms |
| Steady week frame | 4.22 ms | 2.35 ms | 125.0 ms | 48.2 ms |
| Items loaded | 8,179 | 8,179 | 159,471 | 159,471 |

The item count is identical before and after, and so are the items (the existing `calendar_view` and `reminders`
tests, `loads_timed_all_day_cancelled_and_recurring_events_sorted` among them, pass; three of them build their
expected items through a helper now), which is the check that nothing was dropped.

Kept, in the order measured (each alone, then together as above):

1. **`CalendarFile::occurrences_until(stop)`** (`app-calendar/src/lib.rs`): the same expansion with each open-ended
   series stopped, on an in-memory copy, at the date `stop(DTSTART)` gives. A rule with its own `COUNT` or an earlier
   `UNTIL` is untouched, a series starting after the stop still yields its first date, and the file on disk is
   never rewritten (the serialisation is compared in the test). `calendar_view::load` stops at the later of the
   window's end and the series' own first window, plus two days for the viewer's clock; the reminder poll stops at
   today plus its furthest-ahead relative alarm plus two days, and expands nothing for a series without an alarm.
   Tests: `a_stopped_series_is_the_unbounded_one_cut_at_the_date` (nine rule shapes, one file and alone, equal to the
   unbounded list filtered by date, exception instance included), `a_stop_expands_years_not_the_whole_cap`, and
   `an_open_ended_series_fires_its_early_alarm_and_a_quiet_one_costs_nothing` (a yearly event with a week's notice).
2. **One copy for a file of many series.** `occurrences` cloned the whole file once per series and hid the others;
   it now clones once and swaps component types in place. A file with no recurring event returns at once.
   `occurrences()` of one `.ics` of 5,000 events (1,000 series): 11.31 s -> 5.24 s, 500 events 576 -> 523 ms
   (this path is only the edit and skip code now, not the load).
3. **Occurrences grouped by UID** once per file instead of filtered per event (`load` and the poll were O(events x
   occurrences) in a file of many series).
4. **`CalendarItem` shares its event** (`Arc<ItemEvent>`, reached through `Deref`, so `item.uid` reads as before)
   and one `Arc<str>` per distinct `HH:MM` for the load: an item is about 48 B (`Arc`, two dates, the time, the
   start) instead of a struct holding five owned strings and a vector. The `RssAnon` rows above are changes 1 and
   4 together; they were not split.
5. **`CalendarData` caches what a frame asks of the whole set** (`event_count`, `categories`, the longest span) and
   answers `events_on` and `next_per_event` from a binary-searched window of the start-sorted items. Test
   `the_sorted_window_finds_what_a_full_scan_finds` compares both against the scan they replaced for spans from 0
   to 30 days over 220 days.

Not changed, with the number:

| Idea | Result | Why not |
|---|---|---|
| Import (`import_file`) without a directory `fsync` per resource | 500 events 355 ms, 5,000 events 13.4-16.0 s, 0.7 ms and 3.2 ms a resource; a Python probe of the same temp file, `fsync`, link, directory `fsync` reads 1.2-1.9 ms a file and 0.7 ms of that is the directory | Disk-bound and the write path is non-negotiable; it blocks the UI thread, which is [M61-024](tasks/M61-024-ics-import-off-the-ui-thread.md) |
| Calendar window of two years each side | a daily series is 1,460 items, 100 daily series 146,000 | A behaviour limit (`shortcut` in `calendar_view.rs`), not a measurement; an item is about 48 B now |
| Skip unparsed files in the poll (`contains("VALARM")`) or cache by mtime | parse is about 10 us a file: 55 ms of the 200 ms load and the 69 ms poll at 5,500 files, 3 ms at 330 | Real but small at a student's calendar; [M61-026](tasks/M61-026-calendar-skip-unchanged-files.md) |
| Fewer items in the Day panel and week column | 170 events a day: Day row about 80 us (`item_row_stacked` measures text), week pill about 20 us; 17.1 ms month, 48.2 ms week at 5,500 files | A virtualised list or a cap changes what the user sees: [M61-025](tasks/M61-025-day-list-with-hundreds-of-events.md) |
| `shrink_to_fit` on the loaded items (growth slack of up to 2x) | 5,500 files +13,696 against +13,680 KiB, 330 files +816 KiB both | No gain; reverted |
| calcard expansion itself | about 1.1 us an occurrence (3.8 M in 4.2 s) | No range API in calcard 0.3.14 (pinned); the stop above is the range |

Left with a measured cause: a month frame of a calendar with 100 daily series is 17.1 ms (a frame) and the week
frame 48 ms ([M61-025](tasks/M61-025-day-list-with-hundreds-of-events.md)); the calendar loads and the event picker
before the tab loaded it read on the UI thread ([M61-026](tasks/M61-026-calendar-skip-unchanged-files.md));
importing blocks the window ([M61-024](tasks/M61-024-ics-import-off-the-ui-thread.md)).

### Part 2: Home, math, dialogs, settings and themes

New ignored probe `app-ui/src/shell/tests/surfaces_perf.rs`: each surface on a fresh shell of one vault (200 notes, a
30-event calendar), the first frame already drawn; "first" is the call plus its first frame, "steady" the median
of five further frames, "touch" the first interaction and its frame, called on the state directly (a key press in
the headless harness costs 3.9 ms by itself, measured on a key the shell ignores, so presses are not used). Every
row checks that the surface is on screen (`NOT OPEN` would print). Headless frames: element tree, layout and paint
into a scene, not the GPU.

```
cargo test --release -p app-ui --lib small_surfaces_cost -- --ignored --nocapture --test-threads=1
cargo test --release -p app-ui --lib theme_picker_cost -- --ignored --nocapture --test-threads=1
```

| Surface | First (call + frame) | Cold (first of 5) | Steady frame | First interaction + frame |
|---|---:|---:|---:|---:|
| Nothing open (reference) | 0.96 ms | 0.95 ms | 0.95 ms | 3.97 ms (a no-op key: the harness) |
| Home | 1.09 ms | 1.49 ms | 1.01 ms | |
| File / View / Settings / Help menu | 1.56 / 1.87 / 1.30 / 1.21 ms | 1.57 / 1.76 / 1.30 / 1.20 ms | 1.17 / 1.27 / 1.11 / 1.08 ms | |
| Command palette, then the query `theme` | 4.01 ms | 4.06 ms | 2.82 ms | 1.51 ms |
| Quick switcher, then `note 1` | 5.12 ms | 5.97 ms | 1.96 ms | 2.44 ms |
| Theme picker (375 themes), then `nord` | 10.41 ms | 10.42 ms | 1.52 ms | 1.54 ms |
| Math form, then a typeset `\frac{a}{b}+\sqrt{x}` | 4.46 ms | 8.10 ms | 1.71 ms | 1.82 ms |
| Date picker, then three keys and Enter (month grid) | 1.40 ms | 1.46 ms | 1.06 ms | 1.97 ms |
| Unsaved-changes dialog | 1.63 ms | 1.78 ms | 1.19 ms | |
| Welcome guide | 1.86 ms | 1.86 ms | 1.25 ms | |
| Calendar tab, 30 events, then next month | 1.97 ms | 3.61 ms | 1.93 ms | 2.68 ms |
| New event form, then a typed title | 4.12 ms | 4.74 ms | 2.65 ms | 2.74 ms |
| `Config::load` (settings and keymap files, defaults) | 3.6 us | | | |
| `shell::init`, binding every key | 39 us | | | |

**Every surface opens and answers its first interaction inside one frame (16.7 ms at 60 Hz); the slowest are the
theme picker's first frame (10.4 ms, 375 rows measured by the kit) and the cold math form (8.1 ms, the first
`ratex` typeset).** Nothing needed a change, so no code in this part changed. One thing to follow: the picker's
own probe reads 9.3 ms for "open picker + first frame" here and 9.9 ms on `main`, against 5.1 / 4.9 ms in Run 21
(the reference frame with no palette also read 0.73 ms against 0.54 ms), so part of it is the host and part is
unexplained: [M61-027](tasks/M61-027-theme-picker-first-frame.md). Not measured: the GPU side of any surface (headless
frames only), the welcome guide's later steps, the math gallery's categories.

### Idle and start re-check, and the calendar in the real app

`scripts/perf.sh 5`, fat-LTO release, private headless sway; `KSIC_BIN` runs one binary at a time: `main` at the
task's first commit (`5383e20`, built in a worktree) and this branch, alternating the order each round. New in the
script: `PERF_CALENDAR=330` adds a `calendar/` of 330 files (300 one-day events, 30 repeating series: daily,
weekly, monthly and yearly, from 2025-01-01) to the 5-note vault, which Home loads at start and the reminder
thread scans.

| Vault | Binary | Launch to first frame | `RssAnon` | CPU, first 6 s | Wake-ups | Threads |
|---|---|---:|---:|---:|---:|---:|
| 5 notes (3 rounds of 5) | `main` | 44 / 45 / 45 ms | 9.3 MB | 60 ms | 6 /s | 21 |
| 5 notes | this branch | 45 / 46 / 38 ms | 9.3 MB | 70 / 70 / 50 ms | 6 /s | 21 |
| + 330-file calendar (2 rounds of 5) | `main` | 39 / 39 ms | **17.4 / 18.2 MB** | **920 ms** | 6 /s | 21 |
| + 330-file calendar | this branch | 37 / 38 ms | **10.3 MB** | **70 ms** | 6 /s | 21 |

With no calendar nothing moved beyond the noise (the host ran slow in the first rounds, 44-46 ms for both
binaries, and read 38 ms at the end; the same binary swings 7 ms). With a calendar of a student's size the
app held 8 MB more and spent 13x the CPU in its first six seconds on `main`, from the load and the poll's first
scan racing at start; both are gone. Idle wake-ups stay 6 a second: the poll still wakes every 30 s.

Commands: the probes above; `scripts/perf.sh 5`, `PERF_CALENDAR=330 scripts/perf.sh 5` with `KSIC_BIN=<binary>`;
`nix develop -c ./scripts/check.sh`.

## Run 26 - 2026-12-19 (task M61-002): the daily-use paths, three parts

Host: NixOS Linux 7.3.6-zen1, Ryzen 5 7530U (12 threads), 14 GB, NVMe ext4, Rust 1.100.0, `gpui-kit` 0.13.0.
Release, LTO off and 16 codegen units for the probes (`CARGO_PROFILE_RELEASE_LTO=off
CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16`), `MALLOC_ARENA_MAX=1`. The host had a desktop Electron GPU process
running during part of the day, which moved a start-time reading from 37 to 45 ms; the start check below is
an A/B of two binaries run alternately for that reason. Method per part, the commands, and what was kept:

### Part 1: editor (open, keystroke, scroll, memory, 20 KB to 10 MB)

Probes already in the tree (`shell/tests/open_perf.rs`), two fixtures (`KSIC_BENCH_UNIQUE=1` numbers every
block, like a real note); `KSIC_BENCH_KEYS=N` is new (types N characters, so two callgrind runs diff to one
keystroke):

```
KSIC_BENCH_SIZES=20000,200000,1000000,10000000 cargo test --release -p app-ui --lib typing_frame_cost -- --ignored --nocapture --test-threads=1
KSIC_BENCH_SIZES=... cargo test --release -p app-ui --lib open_note_cost   -- --ignored --nocapture --test-threads=1
KSIC_BENCH_SIZES=... cargo test --release -p app-ui --lib open_note_memory -- --ignored --nocapture --test-threads=1
```

| Mixed-Markdown note | 20 KB | 200 KB | 1 MB | 10 MB |
|---|---:|---:|---:|---:|
| Keystroke (edit and frame), repeated / unique lines | 1.5 / 1.5 ms | 6.4 / 6.6 ms | 30.7 / 33.0 ms | 297 / 330 ms |
| Load and editor, repeated / unique | 4.1 / 5.8 ms | 9.9 / 26.9 ms | 35 / 117 ms | 342 ms / 1.16 s |
| First frame, repeated / unique | 1.4 / 1.5 ms | 5.5 / 6.8 ms | 26.6 / 33.4 ms | 329 / 422 ms |
| Steady frame, repeated / unique | 0.97 / 0.95 ms | 1.8 / 1.9 ms | 7.4 / 6.8 ms | 70 / 60 ms |
| Memory on open (`RssAnon`, MB = 1,000 KiB), repeated / unique | +1.1 / +1.6 | +7.1 / +10.7 | +30.9 / +47.4 | +307 / +490 |

After the one change kept (below) the same probes read: keystroke 1.46 / 6.78 / 30.6 / 297 ms (repeated) and
1.48 / 6.52 / 32.2 / 324 ms (unique), open, first and steady frames and memory within 2% of the table: **no
measurable change, which is the result.** Every figure grows linearly with the row count (a 10 MB note is 10x
a 1 MB one to within 10%), so there is no hot spot, only a per-row cost: a 200 KB note (the size of a long
note) keystrokes in 6.4 ms and steady-frames in 1.8 ms, inside a frame.

Where the keystroke goes (callgrind, difference of an 11 and a 41 keystroke run, 1 MB mixed note, 66,000
rows; `perf` is blocked here by `perf_event_paranoid=2`): 269 M instructions a keystroke, `shape_for` 66% of
the whole probe and `shape_document` 56% of it. Self cost is flat: the row loop 15%, `WordCount::new` 8%,
memcpy 5.5%, `prepaint` 4%, then `trim` / `list_prefix` / `image_row` / `embed_line` / `content_direction_opt` /
`contains_rtl` classification about 12% together and 55 functions below 2%. An open of a unique-line 1 MB
note (profiled on the build that still had the two reverted guards) is 1.5 G instructions: ICU line breaking 5.6%, `prepaint` 4.8%, `shape_document` 4.8%, memcmp 4.2%,
memcpy 3.8%, the line-layout cache 3.4%, the coalesce of shaped runs 3.1%, `scan_inline` 3%. Also flat.

Kept: `WordCount::new` takes an ASCII path (one table lookup a byte): 0.76 -> 0.39 ms for 1 MB (a microbench,
ignored, not kept), 1.3% of a 1 MB keystroke and 0.07 ms at 200 KB; the Unicode loop is unchanged and a test
checks both against `split_whitespace().count()` on Unicode spaces. Instruction share is not time: callgrind
put this function at 8% of a keystroke, the microbench puts it at 1.3% of the wall time.

Tried and rejected (reverted, `vendor/zorite-editor` is unchanged, so `PATCH.md` is too):

| Idea | Result | Why not |
|---|---|---|
| `line.contains("![")` before `image_row`, `contains("![[")` before both `embed_line` calls | A first wall run read -6 to -7% (30.7 -> 28.5 ms at 1 MB). Callgrind per keystroke: 268.6 M before, 273.0 M after | The guard costs what it skips (`is_contained_in` +11.7 M, memcmp +9 M, against `trim_matches` -9.3 M and `starts_with` -5 M). The wall gain was run noise (+-2 ms between identical runs here) |

Open: the cost is `shape_document` and `prepaint` visiting every row on every frame, in a 1,000-line loop
whose per-row result depends on fence, alert, list-number and table state. A reuse of the previous frame's
per-row results with an exact guard, on top of the sparse channels of M61-017, is the one lever that scales:
[M61-020](tasks/M61-020-incremental-shaping.md) (with the profile above), after
[M61-017](tasks/M61-017-large-note-dense-channels.md). Run 13 judged it too risky for one session; this
session did not change that.

### Part 2: vault index and search at 5,000 and 50,000 notes

New ignored probe `app-core/tests/index_bench.rs` (a deterministic generated vault, 22 MB / 229 MB, about
4.5 KB a note in folders of 100, frontmatter, tags, wikilinks, headings, planted words):

```
KSIC_BENCH_NOTES=5000,50000 KSIC_BENCH_RUNS=5 cargo test --release -p app-core --test index_bench -- --ignored --nocapture
```

| Stage | 5,000 before | 5,000 after | 50,000 before | 50,000 after |
|---|---:|---:|---:|---:|
| First index (`rebuild`), median of 3 | 7.1 s (7.1-10.5) | **4.0 s (3.8-4.9)** | 97 s | **67 s** |
| Rescan on an empty db (what the app runs) | 9.8 / 6.1 s | 4.8 / 4.5 s | 92.9 s | **54.0 s** |
| `rescan`, nothing changed (every start, in the watcher thread) | 22.1 / 20.6 ms | **16.0 / 15.2 ms** | 226 ms | **162 ms** |
| `sync_paths`, one note (every save, in the watcher thread) | 6.2 / 6.1 ms | **3.3 / 3.3 ms** | 67 ms | **34 ms** |
| Walk (`list_entries`) | 3.3 ms | 3.3 ms | 33.8 ms | 34.3 ms |
| Open the existing index / `note_paths` | 0.13 / 0.55 ms | same | 0.11 / 5.4 ms | same |
| Search, common word / rare word | 2.2 / 1.2 ms | 2.2 / 1.2 ms | 8.6 / 2.5 ms | 8.5 / 2.6 ms |
| Search, two words (substring path) | 19.9 ms | 19.2 ms | 101 ms | 102 ms |
| Search, substring | 4.3 ms | 4.2 ms | 15.4 ms | 15.7 ms |
| `Resolver::new` (every wikilink click, UI thread) | not measured | 0.86 ms | not measured | 14.6 ms |

The 5,000 columns are two alternated runs of the old and the new `index.rs` (A/B/A/B; the first index swings
with the disk, 3.1-4.9 s on identical code, so a fixed order would mislead); 50,000 is one run each, on the
committed code. Database 123 MB / 1.23 GB, unchanged (no schema change). Search, the walk and the open are
unchanged code and unchanged numbers, as they should be.

Cause of the first index (timing marks around each statement of `insert_note`, not kept): of 5.8 s for 5,000
notes, **3.7 s was one statement**: `INSERT OR REPLACE INTO frontmatter`, 740 us a note for three tiny rows
(plain `INSERT` or an upsert: 5 us). SQLite's REPLACE path with `foreign_keys = ON` is the cost. It is now
`INSERT ... ON CONFLICT (note_id, key) DO UPDATE`, which keeps REPLACE's meaning for a duplicate key. What is
left of the 4 s: the two FTS5 inserts about 2 s (the trigram table 1.6 s of it), parse and the other tables
0.5 s, and the commit (a 120 MB WAL checkpoint: 0.1-4.7 s, the disk's state). Also kept:

- `Index::apply` builds its `Resolver` on the first note it actually indexes (a pass that changes nothing,
  every start, never builds it), reads every indexed row in one query for a whole-vault pass of more than 64
  paths instead of one lookup a note (the hash is read only for a note whose stat changed), and `Resolver`
  is a `HashMap` (it is only looked up). `rescan` and `sync_paths` test membership with a binary search on the
  sorted note list instead of building a `BTreeSet`, and `sync_paths` asks the database about a missing path
  instead of loading every indexed path. Tests: `index_rescan_of_many_notes_uses_the_bulk_rows_and_diffs_the_same`
  (above the threshold: first index, edit, add, delete, backlinks, settled rescan) and
  `search_returns_a_snippet_for_each_hit_in_rank_order`; the 64 existing `app-core` tests pass.

Tried and rejected, with the number (all on the 5,000-note fixture, FTS inserts only, `fts_experiments`, not
kept): committing every 500 notes: inserts 2.0 -> 6.2 s (each commit flushes an FTS5 segment that later
merges); `cache_size` 64 MB 1.8 s, `synchronous = OFF` 2.0 s, `journal_mode = OFF` 1.9 s (inserts do not move;
the commit varies 0.1-4.7 s between identical runs); `columnsize = 0` on both tables 2.0 s; `detail = column`
on the trigram table 1.3 s (a third faster) but FTS5 needs `detail = full` for the phrase queries a substring
of four or more characters becomes: unverified, listed in M61-022. **Two-phase search** (rank without
`snippet()`, then `snippet()` for the 50 winners with `MATCH ... AND rowid = ?`): in isolation a CTE form read
5.8 ms against 10.4 ms for a planted substring, but the per-hit form that shipped to the bench was slower:
substring 4.3 -> 14.5 ms, rare word 1.2 -> 2.5 ms, two words 19.9 -> 24.6 ms at 5,000 notes (each of 50
statements re-evaluates the match); reverted, search code and numbers are the original. A `Resolver` cached on
the vault view would remove the 14.6 ms of a wikilink click at 50,000 notes but would hold about 10 MB there:
not done, under a frame.

Filed: [M61-022](tasks/M61-022-first-index-at-50k.md): the first index of 50,000 notes is still 67 s, 2x worse
than linear from 5,000 (one transaction, a 1.2 GB WAL, FTS5 merges); budget 40 s and search while it runs.
The two-word and substring searches (100 ms and 15 ms at 50,000) are the trigram table's ranking over the
matching rows; no change found that beats it.

### Part 3: sidebar tree, tabs, windows

New ignored probe `app-ui/src/shell/tests/tree_perf.rs` (vaults of 5,000 and 50,000 one-line notes in folders
of 100, the real `Shell` under the headless test harness, release):

```
KSIC_BENCH_NOTES=5000,50000 cargo test --release -p app-ui --lib tree_scale_cost -- --ignored --nocapture --test-threads=1
```

| | 5,000 notes | 50,000 notes |
|---|---:|---:|
| `open_shell` and settle (walk, tree, first note; UI thread) | 11 ms | 53 ms |
| First frame / steady frame | 1.0 / 0.94 ms | 1.0 / 0.93 ms |
| Frame at a new scroll offset (5,050 / 50,500 rows) | 1.2 ms | 1.2 ms |
| Fold or unfold a folder, with its frame | 1.9 ms | 10.5 ms |
| `rebuild_tree` alone | 0.55 ms | 6.5 ms |
| `reload_tree` (walk and rebuild; UI thread) | 3.8 ms | 41.8 ms |
| `rank_paths` (quick switcher, every key) | 0.14-0.34 ms | 1.4-3.7 ms |
| `RssAnon` after the first frames | +3.2 MB | +5.9 MB |
| 30 tabs open: steady frame (one tab: 0.94 ms) | 2.2 ms | 2.3 ms |
| Switch a tab among 30, with its frame | 2.3 ms | 2.2 ms |
| `save_workspace` call on the UI thread (the write is background) | 1.6 us | 1.0 us |
| `RssAnon` with the 30 tabs open | +4.7 MB | +4.2 MB |

The tree is already virtual (M44, M8-009): a frame is 1 ms whether it holds 5,000 or 50,500 rows, and the
workspace save, which M49 moved off the thread, costs a microsecond. Nothing in this part is over a 60 Hz
frame except what runs the vault walk on the UI thread (`reload_tree` 41.8 ms and the shell open 53 ms at
50,000 notes) and, marginally, a folder toggle (10.5 ms); the quick switcher's rank is 3.7 ms. 30 open tabs
more than double every frame (1.3 ms more) and hold up to 150 KB each (4.2-4.7 MB for 30).

Not changed, and why: the walk's 34 ms at 50,000 is 0.7 us an entry of `read_dir` and `file_type` (already
one walk); moving it needs the callers that read the lists right after (`create_note`, `rename_entry`) to
patch the lists first, which is a behaviour change worth its own task with tests:
[M61-021](tasks/M61-021-vault-walk-off-the-ui-thread.md) (also the folder-toggle splice). The strip builds every tab each frame (50 us
a tab: label, aria text, drag payload, listeners, a close button with a tooltip) and `next_plan` searches
the previous plan per tab: [M61-023](tasks/M61-023-many-open-tabs.md). **M50-002** (the tear-off and swap
motion of a split tab) is a feature with its own GPUI clock tests, not a measurement, and was **not started**;
it stays `todo`.

One code change in this part: `TreeRows::len` (the probe reads the row count).

### Idle and start re-check

An A/B of the `main` binary (5ac2d80) and this branch, both fat-LTO, `KSIC_BIN` through `scripts/perf.sh 5`,
six rounds alternating the order: launch to first frame **36.0 ms** (main) against **36.8 ms** (here)
(medians of 5, every round: main 36, here 36-37; one 67 ms outlier run on this branch), a difference of
0.8 ms (2%), at the edge of noise, `RssAnon` 9.3 MB both, CPU in the first 6 s 50 ms both, threads 21, idle
wake-ups 6 a second both. The first run of this branch read 47, then 45 and 44 ms: the same binary read 37 ms
once the desktop's Electron GPU process had calmed down, so the 44-47 ms was host load, not code. No start-path
code changed (the rescan runs in the watcher thread after the first frame).

Commands: the three probes above; `scripts/perf.sh 5` and `KSIC_BIN=<binary> scripts/perf.sh 5` for the check;
`nix develop -c ./scripts/check.sh`.

## Run 25 - 2026-12-19 (task M61-009): a large note's first frame measures, it does not keep

Host as Run 24. Headless `#[gpui_kit::test]` probes, release test profile (LTO off),
`MALLOC_ARENA_MAX=1`, the app's `GLIBC_TUNABLES`, 3 rounds, medians; `main` 5337e08 against this
branch, same probe files, the old editor with `git stash push vendor/zorite-editor`:

```
KSIC_BENCH_SIZES=2000,20000,200000,1000000 cargo test --release -p app-ui --lib typing_frame_cost -- --ignored --nocapture
KSIC_BENCH_SIZES=2000,20000,200000,1000000 cargo test --release -p app-ui --lib open_note_cost -- --ignored --nocapture
```

| Mixed-Markdown note | Before | After | Change |
|---|---:|---:|---:|
| 200 KB, keystroke (edit and frame) | 5.71 ms | 4.76 ms | -17% |
| 1 MB, keystroke | 26.9 ms | 23.9 ms | -11% |
| 200 KB, load and editor | 11.8 ms | 7.7 ms | -35% |
| 200 KB, first frame | 6.94 ms | 5.58 ms | -20% |
| 1 MB, load and editor | 48.0 ms | 34.7 ms | -28% |
| 1 MB, first frame | 31.4 ms | 27.4 ms | -13% |
| 1 MB, steady frame | 6.35 ms | 6.70 ms | +5% |
| 2 KB / 20 KB keystroke, steady frames | 0.75 / 1.16 ms | 0.76 / 1.12 ms | within noise |

What changed (`vendor/zorite-editor`, `PATCH.md`): the first frame of a note of 400+ rows has no shaping
band yet and shaped and kept every row. It now measures rows below two viewports without keeping
their lines, and a short ASCII row is measured without shaping it (the bytes at 1.2 em fit the wrap
width: one row). The saving is the shaping and layout of the rows nobody sees (RAM.md Run 17 has the
memory). The steady frame is 5% slower: the shaped lines sit behind `Lines::get`, a branch per row read.
Idle is untouched: `scripts/perf.sh 5` on the fat-LTO build gives 37 ms, `RssAnon` 9.3 MB, 77.5 MB
resident, 21 threads, 6 wake-ups a second, CPU in the first 6 s 50 ms (a first run read 60 ms; the
same binary read 50 ms, raw ticks 5 and 6, on a rerun of 8).

Tried and rejected, with the number: static glibc `trim_threshold` / `top_pad` in the re-exec, which
cut the 1 MB note's memory by 8 MB, made a 1 MB keystroke 22.5 -> 37 ms (+65%), a 200 KB one 4.6 -> 6.9
ms and a steady 1 MB frame 6.7 -> 12.9 ms (RAM.md Run 17). Open: every frame of a large note builds
about 14 MB of dense per-row vectors (`PackedDoc::unpack`, `shape_with`); making them sparse or shared
is the next speed and memory step for large notes (M61-017).

## Run 24 - 2026-12-19 (task M61-001): the system font scan leaves the start path

Host: NixOS Linux 7.3.6-zen1, Ryzen 5 7530U, RADV. `scripts/perf.sh 5` (Run 14 method: private
headless sway 1280x720, 5-note vault, `MALLOC_ARENA_MAX=1`, fat-LTO release build, medians of 5).
Rust 1.100.0, `gpui-kit` 0.13.0.

Baseline (`main` cacfe74): 59 ms (57-61) to first frame, `RssAnon` 9.8 MB, `RssFile` 73.9 MB,
CPU 80 ms in the first 6 s, 6 wake-ups a second, 21 threads, 57.4 MB stripped.

Where 59 ms goes (probes, not kept in the tree; `perf` is not installed, so one-off
`eprintln!` timing in the vendored crate, `strace -f --seccomp-bpf -ttt` for the order of
events, `perf record -F 20000 -e cpu-clock:u` through `nix shell nixpkgs#perf` for the user-space
profile; the app logs `starting`, the GPU hint, adapter selection and `first shell render` with
microsecond stamps):

| Phase | ms |
|---|---:|
| exec, loader, `vulkan_pin` re-exec, `app_runtime::init` | ~5 |
| `CosmicTextSystem::new`: scan of 614 system font faces (`FontSystem::new`, measured 19.7-20.7 ms in 3 runs) | **20** |
| Wayland platform, `gpui_kit::init`, theme init, window request | ~4 |
| Vulkan instance + adapter enumeration (RADV and its LLVM loaded here) | ~21 |
| Device and surface test | ~5 |
| First frame | ~2 |

The `perf` samples of the first 4 s put 18% of user CPU in `ld.so` (symbol lookup and
relocation of the Vulkan driver and LLVM), 29% in libc (malloc, memmove, `readlink` and path
canonicalisation from the font scan), the rest in the app.

Change (D-0073, approved by the user): `CosmicTextSystem::new` starts with no system fonts.
ksic's UI font is the bundled IBM Plex Sans in every role, so nothing it draws needs them. The
scan runs once, on the first printable glyph no loaded font covers (the line is shaped again),
on `all_font_names`, or at once with `KSIC_SYSTEM_FONTS=1`. `app-ui` registers the bundled
fonts before `gpui_kit::init` so the kit's monospace probe has a font to fall back on (without
it GPUI panics: `failed to resolve font 'DejaVu Sans Mono'`).

Same fat-LTO build, the env var toggling the old behaviour (so only the change differs), 5 runs:

| Idle, 5-note vault | Eager scan (`KSIC_SYSTEM_FONTS=1`) | On demand | Change |
|---|---:|---:|---:|
| Launch to first frame | 59 ms (58-59) | **37 ms (36-38)** | **-37%** |
| `RssAnon` | 9.8 MB (9.77-9.81) | **9.3 MB (9.25-9.46)** | -0.5 MB |
| `RssFile` | 74.2 MB | 68.3 MB | -5.9 MB |
| Total resident | 84.0 MB | 77.6 MB | -6.4 MB |
| CPU, first 6 s | 80 ms | 50 ms | -30 ms |
| Threads, idle wake-ups | 21, 6 /s | 21, 6 /s | none |

A non-LTO build of the same two gave 62 -> 39 ms, so the saving does not depend on LTO. A
vault whose note names hold Japanese and an emoji (`日本語のノート`, `Rocket 🚀`) shows both
rendered, with one `loaded 614 system font faces in 21 ms` log line, on the first frame that
holds them. A Latin vault logs none.

Idle wake-ups, per thread over 20 s: the two `blocking` pool threads wake twice a second each
(`blocking` 1.7.0 keeps idle threads and re-waits 500 ms; they exit only above
`BLOCKING_MAX_THREADS`, whose minimum is 1) and the notify debouncer twice: 6 /s, no other
source. Tried and rejected: `BLOCKING_MAX_THREADS=1` would stop one thread, but the pool is
also what the D-Bus tasks run on, so a limit of 1 can starve them; not measured, not kept.

Measured, not kept: setting `GLIBC_TUNABLES`, `VK_LOADER_DRIVERS_SELECT` and `KSIC_VK_PINNED`
before launch (no re-exec) gives 57 ms against 59, so the self re-exec in `vulkan_pin.rs`
costs about 2 ms; it cannot go without `unsafe` or a packaged wrapper, so it stays.

Not done, filed: overlapping the ~21 ms Vulkan init with the start (the instance needs the
window's display handle, so it cannot start before the window) and the in-use CPU scenarios
(part 2 of the task) are [M61-015](tasks/M61-015-start-vulkan-overlap.md) and
[M61-016](tasks/M61-016-cpu-in-use.md).

Commands: `nix develop -c ./scripts/perf.sh 5` (with and without `KSIC_SYSTEM_FONTS=1`);
check: `nix develop -c ./scripts/check.sh`.

## Run 23 - 2026-12-19 (task M59-001): a scenario harness, and the head-to-head dropped

The task was a head-to-head against VS Code, Zed, Obsidian and Logseq. The user dropped it
the same day ("let's just maximize"), so no competitor number is recorded and none was
estimated. What stays is `scripts/compare.sh` (+ `compare.py`): ksic alone by default, one
private headless sway (1280x720, real GPU), a generated 5,000-note vault (50 folders,
~20 MB) plus a 1 MB and a 200 KB note, the same keys through `wtype` and screen captures
through `grim`, memory/CPU/context switches summed over the whole process tree from
`/proc`. One discarded warm-up launch, then each run restarts from that warm snapshot (index
built, no open tabs). A step whose effect is not on screen is "unverified", never a number.
Other installed editors can be added with `COMPARE_APPS=ksic,vscode,zed`; they were only
smoke-tested once each (no medians), which is why no numbers are kept.

Method grounding (official sources): memory fields `RssAnon`/`RssFile`/`RssShmem`, `VmRSS`
as their sum, and `Pss` from `smaps_rollup` are defined in the kernel's
`filesystems/proc` documentation and `ABI/testing/procfs-smaps_rollup`. VS Code's own
documented tools (Startup Performance, `--prof-startup`, Process Explorer, `code --status`;
github.com/microsoft/vscode/wiki/Performance-Issues) are in-app, so they cannot be compared
across apps; that is why the harness watches from outside. Setting names used for the
smoke runs: Zed `telemetry`, `auto_update`, `session.trust_all_worktrees` (zed.dev/docs);
VS Code `chat.disableAIFeatures` (code.visualstudio.com/docs/supporting/faq), without
which VS Code 1.148 focuses its Copilot chat and a Return starts a GitHub sign-in.
Obsidian is closed source and free to use (obsidian.md/license); Logseq is AGPL-3.0 and its
desktop app is installed by a script (github.com/logseq/logseq). Neither was installed here.

`scripts/compare.sh 5`, ksic `032f116` (same code as 0.1.4-preview; docs-only commits since),
release build, host: NixOS Linux 7.3.6-zen1, Ryzen 5 7530U, 16 GB; host busy 1.0-1.2% before
every run (the harness waits for <= 4%). Medians of 5 (min-max):

| ksic, 5,000-note vault | Value |
|---|---:|
| Launch to window mapped (sway event) | 104 ms (103-111) |
| Launch to first painted frame (grim, ~25 ms steps) | 174 ms (171-192) |
| Idle `RssAnon` / PSS | 14.1 MB (14.0-14.1) / 63.3 MB |
| Threads, wake-ups idle | 21, 6 /s |
| CPU, first 6 s / idle per 20 s | 170 ms / 0-10 ms |
| `RssAnon` / PSS after opening the 1 MB note | 79.4 MB (79.4-79.9) / 135 MB |
| CPU to type 1,000 characters in a 200 KB note | 4,040 ms (3,870-4,070), 6,968 context switches |
| CPU to move the caret down 300 lines there | 1,610 ms (1,590-1,660) |
| Search 5,000 notes (3 hits), last key to settled results | 75.5 ms (74.0-90.9), 80 ms CPU |
| Open the 1 MB note, Enter to settled | not measured: the screen kept changing for the whole 3 s watch (first reading 3,016 ms was the cap; the harness now reports "unverified") |

Read these with care. They are not comparable with `perf.sh` (5-note vault, 61 ms from the
app's own log, 9.9 MB): the vault is 1,000x bigger and "painted" is seen from outside, about
a capture step after the app's own line (a cross-check line from the log came out at 73 ms
in the smoke run). Typing costs include `wtype`'s 2 ms key pacing; the number is for tracking
ksic against itself. Findings, each filed or logged where it will be worked:

- The 1 MB note costs +65 MB `RssAnon` (goal +20 MB) - M61-009.
- 1,000 typed characters in a 200 KB note cost ~4 s of CPU (~4 ms per character) - M61-001 part 2.
- Page Down / Page Up do nothing in the editor (ten presses, caret stays on Ln 1) - M61-014.
- Opening a 1 MB note keeps repainting for 3 s or more - needs a finer probe, M61-001 part 2.

Tried and dropped: head-to-head against VS Code 1.148.0 and Zed 1.30.2 (one smoke run each:
they launch and the scenarios run, VS Code needed the setting above); dropped by the user,
not by a result.

## Run 22 - 2026-12-18 (task M57-001): 0.1.4-preview re-measured after the themes

`scripts/perf.sh 5` (Run 14 method, fat LTO, private headless sway), `HEAD` with 373
bundled themes and the new picker, against Run 20's `HEAD` (0.1.3-preview), medians:

| Idle, 5-note vault | 0.1.3-preview | 0.1.4-preview |
|---|---:|---:|
| Launch to first frame | 60 ms | 61 ms (60-63) |
| `RssAnon` | 9.8 MB | 9.9 MB (9.82-10.0) |
| `RssFile` | 73.1 MB | 74.3 MB |
| Threads | 21 | 21 |
| CPU, first 6 s | 80 ms | 90 ms |
| Idle wake-ups | 6 /s | 6 /s |
| Stripped binary | 57.1 MB | 57.4 MB |

Within run-to-run spread for start and private memory (Run 20's own range was 59-93 ms); the
binary grew 0.3 MB (the 17.7 KB of scheme data, the picker and the guide). The README table
is unchanged.

## Run 21 - 2026-12-18 (task M56-001): the theme picker costs one frame, not three

Host: the one above. Release, LTO off, 16 codegen units; headless `#[gpui_kit::test]`
frames; picker over a 5-note vault; 15 open/close rounds, medians. Probe (ignored, kept in
`shell/tests/themes.rs`):

```sh
CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
  nix develop -c cargo test --release -p app-ui --lib theme_picker_cost -- --ignored --nocapture
```

**Cause.** Every theme row was a `CommandItem` with a custom `.child(...)` (the swatch
strip). The kit never counts such an item as unchanged (`same_layout`), so every redraw of
the shell re-filtered the list and laid out all 373 rows (about 10 us each) again, and
each highlight step is a redraw. `theme::apply` itself is 0.05 ms and was never the cost.
The picker also rebuilt 373 `CommandItem`s (about 4 allocations each) on every frame.

| Measure (two runs before, two after) | Before | After |
|---|---:|---:|
| Steady frame, picker open | 10.1 / 8.0 ms | 1.1 / 1.4 ms |
| `preview_theme` (a highlight step; the headless call includes its frame) | 13.5 / 10.3 ms | 1.0 / 1.0 ms |
| Frame after a step | 9.5 / 7.4 ms | 0.7 / 0.7 ms |
| Open picker + first frame | 18.9 / 14.2 ms | 5.1 / 4.9 ms |
| Filter change + frame (n, nord, dark, empty) | 11.0 / 8.2 ms (all queries pooled) | 2.4, 0.9, 3.4, 4.4 ms |
| Frame with no palette open (reference) | | 0.54 ms |
| `open_theme_picker` call alone | | 0.15 ms |
| `theme_command` build per frame | | 0.015 ms |

Applied: rows are plain items (name, keywords, the kit's check on the saved theme), built
once when the picker opens and cloned per frame; the highlight is placed on the first
frame after the list exists (`on_next_frame`) instead of after a 16 ms timer poll. The
picker rows lose their swatch strip (the live preview shows the real theme; the welcome
step keeps its strips). The cost left is the kit measuring every matched row: 4.4 ms for
all 373, 0.9 ms for a name. Cutting it further needs a windowed list in the kit
(an ADR), see the rejected table.

Measured and not the cost: `derive` 16 us per scheme (6.9 ms for all 373, a test only),
`find_bundled` 7 us, `scheme::bundled()` 22 us, `Theme::change` 15 us.

Tried and rejected:

| Idea | Result | Why not |
|---|---|---|
| Keep the swatch but cache the built items | Kit re-measures any item with a custom child on every redraw | The swatch itself is the cost; only dropping it fixes the frame |
| Cap the list to a few rows like the note switcher | Would cut the 4.4 ms | Hides themes that can only be browsed by arrow keys; the cost is already under a frame |
| Pre-derive all 373 palettes | 6.9 ms of work to save 16 us per step | Pure loss |

Not measured: the real-app picker under Xephyr/GPU (only headless frames); no memory
change is claimed.

## Run 20 - 2026-12-17 (task M54-001): the release re-measured, and one harness trap

Release 0.1.3-preview. `scripts/perf.sh` now holds the Run 14 method (private headless sway, real
GPU, fat LTO, welcome guide dismissed, 5-note vault, `MALLOC_ARENA_MAX=1`; `RssAnon`, threads and
`RssFile` read 9 s after launch, wake-ups counted over the next 20 s, start is exec to the
`first shell render` log line). A/B of the Run 14 commit (`ecd2f59`) against `HEAD`, both built
with `cargo build --release -p app-ui`, 5 runs each, medians:

| Idle, 5-note vault | `ecd2f59` | `HEAD` |
|---|---:|---:|
| Launch to first frame | 60 ms (58-73) | 60 ms (59-93) |
| `RssAnon` | 9.8 MB | 9.8 MB |
| `RssFile` | 73.5 MB | 73.1 MB |
| Total resident | 83.3 MB | 82.9 MB |
| Threads | 21 | 21 |
| CPU, first 6 s | 80 ms | 80 ms |
| Idle wake-ups | 6 /s | 6 /s |
| Stripped binary | 57.0 MB | 57.1 MB |

No regression across the Garden work (M37-007 to M37-014). The first run of a batch is sometimes 15 to 30 ms slow (a cold file cache), hence medians.

**The trap.** The first pass of this run read 79-83 ms and 10.7-10.9 MB, 20 ms and 0.9 MB worse than
the table above, with the same binary. The shell had `VK_ICD_FILENAMES` exported (NixOS shells set
it to every installed driver), which skips the app's one-vendor Vulkan pin (D-0066), so the loader
opens all 13 drivers again. The harness now runs the app with `env -u VK_ICD_FILENAMES -u DISPLAY`.
M53-001's log already recorded this; it is now in the script instead of in a log. A user whose
environment sets that variable gets the slower start, nothing else changes.

Large notes, release with LTO off and 16 codegen units (the Run 12 and 13 probes, one invocation):

| Note | Steady frame | Keystroke | Load + editor | First frame |
|---:|---:|---:|---:|---:|
| 2 KB | 0.94 ms | 1.02 ms | 2.9 ms | 0.97 ms |
| 20 KB | 1.02 ms | 1.58 ms | 4.0 ms | 1.5 ms |
| 200 KB | 1.81 ms | 6.96 ms | 14.8 ms | 8.2 ms |
| 1 MB | 7.17 ms | 32.95 ms | 61.9 ms | 38.7 ms |

Run 12 and 13 recorded 7.7 ms and 35 ms at 1 MB; the difference is within the run-to-run spread, not
a change. The Garden figures (5,000 notes: layout 35 ms, zoom step 0.6 ms) are Run 18 and 19's and
were not re-measured: the Garden code has only had a paint-order fix since.

README Performance table and the release note use these numbers.

## Run 19 - 2026-12-17 (task M37-014): the placement rewrite costs nothing

M37-014 moved `place` into a `Placer` with three steps so a bed that grows into a neighbour moves
only what is in its way. Same opt build, fixture and command as Run 18 (`garden_load_phases`,
median of 5, quiet host): `Layout::compute` 34.65 ms (Run 18: 34.4), `Layout::rescaled` 0.60 ms
(0.59). No change beyond noise; nothing else was measured.

## Run 18 - 2026-12-17 (task M37-012): the Garden opens at once, and a zoom step costs 0.6 ms, not 543

Host and fixture as above (5,000 notes in 100 folders, two links each, the vault of Runs 15 to
17). This run needs release-like numbers, so the app-ui tests were built with
`CARGO_PROFILE_TEST_OPT_LEVEL=3 CARGO_PROFILE_DEV_OPT_LEVEL=3 CARGO_PROFILE_TEST_DEBUG=0
CARGO_PROFILE_DEV_DEBUG=0` into a separate `CARGO_TARGET_DIR` (fat LTO is not used): "opt" below.
Runs 14 to 17 used the plain test profile, which is 10 to 25 times slower here, so the two
profiles are never mixed in one column. Every opt figure is a median of 5 unless a run count
is given; one-off probes are `#[ignore]` tests (`garden_load_phases` in `garden.rs`,
`garden_open_cost` and `garden_frame_cost` in `tests/garden_perf.rs`).

**Where a Garden load went** (opt, `garden_load_phases`, before any change):

| Phase | Time |
|---|---:|
| `Index::open` (existing file) | 0.27 ms |
| `vault.list_notes` (the walk) | 3.9 ms |
| `index.rescan`, nothing changed | 22.7 ms |
| `note_summaries` + `link_edges` | 1.8 + 2.0 ms |
| `Garden::build` | 11.1 ms |
| **`Layout::compute` (rem 14)** | **543 ms** |

The load's index work is about 40 ms. The layout was the cost, and it ran on the UI thread on
the first frame after every load, and again for every zoom step (`garden_zoom` recomputed the
whole world). Inside it the search for each unsaved bed's cell was 534 ms (`place`); the wood
was 8 ms. The search scanned about 1 million candidate cells (19,000 for the last bed), each
against every placed bed.

**What changed, and what each step bought** (opt, `Layout::compute`, 100 folders):

| Step | `Layout::compute` | Zoom step |
|---|---:|---:|
| before | 543 ms | 543 ms |
| cells under a placed bed's claim or reach are skipped (BTreeSet), newest bed tested first | 131.6 ms | - |
| the skip flags live in a vector beside the cell list | 34.7 ms | 34.7 ms |
| a zoom keeps the cells (`Layout::rescaled`) | 34.7 ms | 8.4 ms |
| and scales the wood instead of growing it again | 34.4 ms | **0.59 ms** |

The skip is exact: a bed's claim and reach both contain its own top corner, so a cell under
another bed's claim, or whose top corner is inside its reach, overlaps it for every later bed
with no saved cell. `the_fast_placement_picks_the_cells_the_plain_search_does` keeps the old
search as `place_reference` and compares 30 random gardens (3 to 72 folders, a third saved,
some onto each other); widening the skip by 400 px makes it fail on round 8, so it can see a
wrong cell. A zoom scales every length by the rem ratio, so the same cells and trees stand at
any zoom; the cells are searched again only when the saved cells moved.

**Where the Garden is met** (opt, `garden_open_cost`: the test scheduler runs background work
inline, so a figure is the sum of the background load and the first draw, not a UI-thread
freeze; the UI-thread share before was the 543 ms layout):

| Moment | before | after |
|---|---:|---:|
| first open, cold index | 1,210 ms | 719 ms |
| return to the Garden tab | 565 ms | 2.9 ms |
| reload in place (a save while it is open) | 564 ms | 81 ms |
| drag the tab out into a new window: window built | 574 ms | 9.7 ms |
| first frame after any of these | 2.0 ms | 1.9 ms |

A return to the tab read the whole vault again every time (`pane_index` opens the index and
rescans, then summaries, edges, build, layout); it now reads only when something moved. A
torn-off window started from a fresh `GardenView` and showed "Loading garden..." while it did
all of it again; it now takes the live view (world, layout, pan, zoom, selection) as a note
takes its editor. The first open still pays the cold index (a 623 ms index build here) and one
background load; its layout no longer lands on the UI thread.

In the plain test profile, before (quiet host, `garden_open_cost`, one run): first open
15.8 s, return 12.55 s, reload 12.54 s, tear-off 12.59 s. The after run in that profile was
taken while an opt build used every core, so it is not quoted.

**Frame cost** (opt, `garden_frame_cost`, 60 frames, two runs): idle 1.63 and 1.60 ms, pan
1.61 and 1.58 ms, windy 1.61 and 1.59 ms, Home (shell baseline) 0.96 and 0.95 ms. A Garden frame
is 1.6 ms of which 0.95 ms is the shell and 0.65 ms the Garden, with 5,000 notes; a windy day
repaints 20 a second, so about 3% of a core for the frame-building CPU (GPU work not measured).

Tried and rejected, with the reason:

| Idea | Verdict |
|---|---|
| The Garden as its own cached view entity so the wind skips the shell (M37-011) | Not pursued. The shell's share of a release frame is 0.95 ms, 1.9% of a core at 20 a second. `gpui-kit`'s `Root` holds `Shell` as an uncached child and GPUI renders an uncached view on every draw (`gpui-pre` `view.rs`, `request_layout_view`), so a Garden entity could only skip its cached siblings' prepaint and paint, not `Shell::render`. Recommend closing M37-011. |
| Skip the vault rescan inside `pane_index` for later loads | Rejected. It is 22.7 ms of the background load, the watcher does not catch up at start, and a save's index update can lag the reload that follows it. The epoch already removes the repeated loads. |
| Skip dead cells with a `BTreeSet` lookup per cell | Kept only as the first step: 829,536 lookups left `Layout::compute` at 131.6 ms; flags in a vector beside the cell list took it to 34.7 ms. |
| Reload the visible Garden on every watcher batch | Not done: our own saves fire the watcher too, so a save would read the vault twice. The batch only moves the epoch. |

Still open: `Layout::compute` is 34.7 ms at 100 folders (26 ms of it `place`, 160,000 tests of
cells that are blocked but not dead); carrying a bed in Arrange relays out once per cell step
([M37-013](tasks/M37-013-garden-arrange-relayout.md)). Not measured: a real GPU, the Xephyr
app, memory (the layout gained one `Vec<Cell>` of 100 entries and a map of the saved cells).

## Run 17 - 2026-12-17 (task M37-010): the wind adds nothing to a frame and a windy day repaints twenty a second

Same harness as Runs 15 and 16 plus a fourth measure: the same idle frame with a steady wind of
0.6 blowing (`TestWind`), so every visible stem, tree and tuft sways. Test profile, 5,000 notes,
host without the Xephyr app running.

| Measure | idle (dead air) | windy (0.6) |
|---|---:|---:|
| Garden frame | 15.22 to 15.67 ms (4 runs) | 15.25 to 15.41 ms |
| Home frame (shell baseline) | 9.70 to 9.92 ms | same run |

No measurable difference: a plant's sway is four sines and a few multiplications, against
hundreds of vertices painted. (An earlier set of runs read 17 ms both ways while the Xephyr app
sat on a windy day in the background: the host, not the code.)

What does cost is the loop. A windy day repaints the window 20 times a second, and a frame is
the whole shell (9.7 of the 15.2 ms above is the Home baseline). Measured on the real app,
a debug build under a private Xephyr with a software Vulkan device (so the GPU work runs on the
CPU too, a pessimistic setup), `utime + stime` over 6 s:

| Garden state | CPU |
|---|---:|
| a still day, window active | 1% of a core |
| a windy day, loop at 30 frames a second (first cut) | 142% |
| a windy day, loop at 20 frames a second (shipped) | 113% |

The loop is capped by a timer (50 ms), runs only while the Garden is rendered in an active window
and the wind moves, and ends by itself otherwise; a still day, another tab, an inactive window,
reduced motion and View > Garden wind off add nothing. The real fix, the Garden as its own cached
view so a wind frame repaints the canvas and not the shell, is filed as
[M37-011](tasks/M37-011-garden-canvas-view.md).

Not measured: a release build on a real GPU, where a frame is a fraction of this one.

## Run 16 - 2026-12-17 (task M37-009): the redrawn flowers cost 6% of a frame

Same harness, profile and clock as Run 15 (5,000 notes in 100 folders, two links each, 60 idle
and 60 pan frames, test profile, golden hour so daylight is on). A flower is now a tapered stem,
pointed leaves and a head of three tones (petals, a lit copy, an eye): about 36 to 44 corners
where the old star had 10 to 24 and a stroked curve.

| Measure | M37-007 (Run 15) | first cut | final |
|---|---:|---:|---:|
| Garden idle frame | 14.36, 14.32 ms | 15.14 to 15.82 ms (6 runs) | 15.15 to 15.28 ms (4 runs) |
| Home frame (shell baseline) | 9.73, 9.68 ms | 9.34 to 10.08 ms | 9.62 to 9.74 ms |

The Garden's own share (idle minus Home) went from 4.63 ms to about 5.5 ms; a whole frame is
6% longer. The host drifts by 0.3 ms between runs (the Home baseline moved from 9.3 to 10.1), so
only the shape of this is firm.

Where it goes (taken out again; three runs each, final code): no head painted at all, 13.9 ms,
so heads are now 1.3 ms of the frame (0.77 ms in Run 15); no lit copy, 14.87 ms, so the lit
copy is 0.33 ms of that; the rest of the Garden is 4.0 ms against 3.9 ms. Cost follows
vertices again.

Applied: head corners come from per-kind tables built once (no trigonometry per head per frame,
-0.1 ms); stems and the shaded leaves share one path, so an age bucket paints two paths, not
three (a frame paints at most 109 plant paths, pinned by a test); a rose's lit rosette has
10 corners and a star's lit petals are one fan; a head under 5.4 px sheds its lit copy and
one under 3.2 px is a plain diamond, so the zoomed-out garden, where most plants are on
screen, pays little.

Not measured: a release build on a real GPU. The harness's frame is mostly the shell (Home is
9.7 ms of 15.2); the change is a debug-profile cost on a 5,000-note stress vault.

## Run 15 - 2026-12-17 (task M37-007): the Garden's new light, pines and plant kinds cost 1.3% of a frame

`cargo test -p app-ui --lib garden_frame_cost -- --ignored --nocapture`: the headless harness
in `shell/tests/garden_perf.rs` (5,000 notes in 100 folders, two links each, 60 idle and 60 pan
frames). Test profile, so the numbers are relative, not a release measurement. Two runs per
column, same host, the clock in the golden hour so daylight (shadows, bed strips) was on.

| Measure | original (`e983f4b`) | + palette, pines, kinds | + Vec-free polygons | + fewer vertices |
|---|---:|---:|---:|---:|
| Garden idle frame | 14.20, 14.10 ms | 14.62, 14.50 ms | 14.63, 14.61 ms | 14.36, 14.32 ms |
| Garden pan frame | 14.21, 14.13 ms | 14.51, 14.54 ms | 14.70, 14.68 ms | 14.34, 14.31 ms |
| Home frame (shell baseline) | 9.80, 9.76 ms | 9.71, 9.78 ms | 9.83, 9.87 ms | 9.73, 9.68 ms |

The Garden's own share (idle frame minus the Home baseline) went from 4.37 ms to 4.63 ms
(+6%), a whole frame +1.3%.

Where a Garden frame goes (section timers around `paint`, taken out again; per frame, in the
third column's code): trees 0.69 ms, bed slabs 0.98, plant geometry 0.30, then building and
painting the plant paths: ground shadows 0.78, stems 0.43, leaves 0.35, heads 0.77. Cost
follows vertices, not paths: this fixture has 1 stems batch, 1 leaves batch and 3 heads
batches (every note is fresh).

Applied:

- A plant's ground shadow (halo and core under every plant) has 8 and 6 corners where a
  canopy keeps 10. The pools are about 10 x 3 px, so the facets do not show.
- A head under 3.2 px radius (the garden zoomed out, when most plants are on screen) is a
  plain diamond; above it, a star of 10 to 24 vertices.
- Heads batch by kind, four ages and dimmed: at most 24 paint calls, however many plants.
- Pine outlines are path commands and their lit halves join the existing `sunlit` batch:
  no new call and no `Vec` per pine.
- `polygon()` builds a closed polygon with path commands. `PathBuilder::add_polygon`
  collects each polygon's points into a `Vec`, and a frame paints thousands. No measurable
  change in this profile (third column); kept because it is allocation-free and not slower.

Not measured: a release build on a real GPU (the section timers and `perf` were taken in
the test profile; `perf record` cannot open events inside the agent sandbox).

## Run 14 - 2026-12-17 (task M53-001): an idle window wakes six times a second, not thirty-two

Same host and harness as RAM.md Run 14 (private headless sway, real GPU, release fat LTO, welcome
guide dismissed). Idle means the Home tab open, no input, counted over 20 s after 8 s of settling
from `voluntary_ctxt_switches + nonvoluntary_ctxt_switches` of every thread in
`/proc/<pid>/task/*/status`:

| Thread | `main` | M53-001 |
|---|---:|---:|
| UI thread | 4.2 /s | 0 |
| GPUI timer thread | 8.0 /s | 0 |
| 12 GPUI workers | 0.7 /s each (8.4) | 0 |
| `notify-rs` debouncer | 8.1 /s | 2.0 /s |
| 2 `blocking` pool threads | 2.0 /s each | 2.0 /s each |
| **Total** | **32.6 /s** | **6.0 /s (-82%)** |

CPU over the 20 s: 0 to 2 ticks (10 ms each) both ways, so the saving is wake-ups, not busy time.
`cargo test --release typing_frame_cost` is unchanged (see RAM.md Run 14 for the numbers).

Applied:

- **Vault watcher wakes the UI by channel.** `Shell::start_watch` polled an `AtomicBool` every 250 ms
  (marked `shortcut: ... upgrade when the idle wake-ups show in a power profile`). Each poll woke
  the timer thread, a worker and the UI thread. `app-ui/src/wake.rs` is a 60-line waker-based
  one-slot channel (a `Mutex`, no dependency); the task sleeps until the watcher's callback sends,
  waits `WATCH_POLL` once to let a burst of events land, clears what arrived meanwhile and reloads
  once. Dropping the watcher drops the sender, which ends the task. Test: send/wake/collapse/clear/
  close order with a counting waker. Live check under headless sway: a second program appended a
  line to the open note and it appeared in the window within 4 s (screenshot with `grim`).
- **Debouncer tick = its timeout.** `notify-debouncer-full` ticks at a quarter of the debounce
  (125 ms for 500 ms) unless told otherwise. `new_debouncer(debounce, Some(debounce), ..)` ticks at
  500 ms. An external change reaches the index and the window up to 375 ms later (worst case
  about 1.25 s after the write instead of 0.9 s); nothing reads the delay.
- **Start time** moved 63 -> 58 ms (7 runs each, exec to the `first shell render` log line) and CPU
  in the first 6 s 90-100 -> 80-90 ms. No startup work was removed on purpose; the fixed-address
  link removes the loader's relocation pass over 3.7 MB, and four worker threads start instead of
  twelve. Both are within a few ms of each other in isolation and were not separated.

Found, not changed: the two `blocking` threads wake every 500 ms forever (the `blocking` crate's
idle timeout loop). They are started by the power-mode D-Bus listener inside `gpui-pre-linux`,
whose battery-saver frame throttling is worth more than the 4 wake-ups a second.

## Run 13 - 2026-12-17 (task M52-003): the typing path, and every provider replayed

Same host and build as Run 12. New ignored probe `typing_frame_cost` times a whole keystroke
(one character inserted in the middle of the note, the events it sets off, then the frame):

```sh
CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
  nix develop -c cargo test --release -p app-ui --lib typing_frame_cost -- --ignored --nocapture --test-threads=1
```

| Note | Keystroke before | after |
|---:|---:|---:|
| 2 KB | 1.05 ms | 1.01 ms (noise) |
| 20 KB | 1.82 ms | 1.57 ms (-14%) |
| 200 KB | 9.9 ms | 7.9 ms (-20%) |
| 1 MB | 47.2 ms | 35.1 ms (-26%) |

Medians of two invocations each; before/after run back to back. Where a 1 MB keystroke went
(timing marks): structural scan 8.3 ms, shaping 23.6 ms, packing the cache 1.7 ms, the rest
(layout, paint, shell) about 12 ms. Applied:

- **Scan skips passes that cannot match.** Table, mermaid, math, property and alert-fold scans
  run only when the note contains their trigger text; 8.3 -> 1.5 ms. Each pass's output
  requires the trigger (checked against the source of every pass), and each also did its own
  split of the whole text.
- **One line table.** `line_starts` uses memchr (it was a byte filter) and both the scan and the
  shaper build their lines from it instead of two more `split('\n')` passes.
- **A fast hasher** for the per-row cache keys and the `u64`-keyed maps (SipHash was 8% of the
  instructions). Not DoS-resistant, which keys built from the user's own text do not need; the
  run cache still compares the stored text on a hit.
- **Word count** in one pass instead of two, and `note_changed` marks the generation counted so
  the next frame does not repeat the scan. The probe does not show this one (the work is a few
  ms at 1 MB, inside the noise of the 35 ms); the callgrind total fell with it. A unit test
  checks the count equals `split_whitespace().count()` on Unicode spaces.
- **Open also gets faster** (same probe as Run 12): 1 MB load + editor 85 -> 65 ms, first frame
  46 -> 41 ms; steady frames unchanged. Callgrind of the typing probe: 6,654 M -> 4,394 M
  instructions (-34%).
- **Every provider is replayed** in the shaping cache, not only image and math: chip, embed
  (by view identity and height), mermaid and code highlight (re-run, so a note with a slow
  highlighter gains nothing from the cache; ksic installs none). A test covers chip and highlight.

Memory: a 1 MB open is +52,204 KiB, 1 MiB (+2%) above Run 12's +51,144; 200 KB is unchanged
(+10,584 against +10,604 KiB).

Not done, and why: the shaping loop still visits every row (about 0.3 us each, 20+ ms at 1 MB).
Making typing touch only the edited row needs row-level reuse across edits, and a row's
result depends on context (fences, lists, tables, alert runs); an edit that changes that
context would need to be detected exactly. Rejected as too risky for this task. Code and
list rows are also never band-skipped, which the fixture (a third of its rows) overstates for
ordinary prose.

## Run 12 - 2026-12-17 (task M52-002): reuse a note's shaping across frames

Same host, fixture, profile and probe as Run 10 (release, LTO off, 16 codegen units, headless
`#[gpui_kit::test]` harness, mixed Markdown at about 66 rows per KB). Temporary timing marks
(not committed) around `shape_document` showed the share of a steady frame: one shaping a
frame, 21.5 ms of 31 ms at 1 MB (69%) and 4.2 of 6.6 ms at 200 KB (64%). Every repaint
shaped the whole document again: a caret blink, a scroll inside the shaping band, a hover.
A frame whose inputs equal the last shaping's now reuses it (`shape_for` in the vendored
editor, key and rules in `vendor/zorite-editor/PATCH.md`). Medians of two invocations, each
the median of 5 opens:

```sh
CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 KSIC_BENCH_SIZES=2000,20000,200000,1000000 \
  nix develop -c cargo test --release -p app-ui --lib open_note_cost -- --ignored --nocapture --test-threads=1
```

| Note | Steady frame before | after |
|---:|---:|---:|
| 2 KB | 0.95 ms | 0.97 ms (below the 400-row threshold, unchanged) |
| 20 KB | 1.50 ms | 0.94 ms (-37%) |
| 200 KB | 6.6 ms | 1.9 ms (-71%) |
| 1 MB | 31.1 ms | 7.7 ms (-75%) |

First frame (a miss that also stores the copy): 1 MB 48.7 -> 45.8-49 ms, 200 KB about 9.8 ms,
both within noise of before. 20 KB's steady frame now sits at the shell's own 0.94-0.97 ms
floor.

Memory: the cached copy keeps the per-row slots sparsely and shares the shaped lines. A dense
copy cost +9.4 MiB at 1 MB (+18%); sparse costs 0: a 1 MB open is +51,144 KiB against
+51,172 KiB before, 200 KB +10,604 against +10,784 KiB (`open_note_memory`, two runs each).

Correctness: tests `shape_reuse` (idle frames reuse; an edit shapes again and the new row is
laid out; an image provider that changes between frames, with no setter call, shapes again).
Both fail when the key ignores the content generation or the provider replay is skipped
(checked by breaking each in turn). The whole `app-ui` suite passes (497).

Not cached, by design: documents under 400 rows, a chip, embed, mermaid or code-highlight
provider (ksic installs none of them), a resize drag or block edit, and right-to-left rows.
`shortcut: image and math providers only, upgrade when ksic installs another provider.`
Typing still shapes the whole document per keystroke (the content generation changes); that
cost is the next lever, via the per-row run cache.

## Run 11 - 2026-12-17 (task M52-001): shaping loop checked, not changed

Checking the M51-001 claim that the per-row loop in `shape_document` is the main cost left
in a large note's frame. Callgrind of the same 1 MB probe (release, LTO off, whole test
process, 5,476 M instructions): `shape_document` itself 13%, SipHash 7.5%, `memcmp` 3.3%,
`malloc`/`free` about 7%, `memchr` 3.2% (the `split('\n')` collect), `contains_rtl` 2.4%,
`trim`/`list_prefix`/`starts_with` about 6%. No single cost over 13%, so a hasher swap would
be worth about 7% of the 1 MB frame (30 ms) and nothing at typical sizes (20 KB: 1.5 ms).
The real lever is not reshaping the unchanged document on a caret-blink frame (it reshapes
every frame today), which needs a key over every input the providers read (images, math,
folds, diagnostics) and the editor's tests around it. Not done; a task of its own.
Memory and GPU results of this task: RAM.md "GPU blocks and the note's second copy".

## Run 10 - 2026-12-16 (task M51-001): opening and repainting a note

Same host as above. Release, LTO off and 16 codegen units for build time
(`CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16`), headless
`#[gpui_kit::test]` harness, fixture generated by the test (mixed Markdown: headings, prose,
lists, task items, a fenced code block, wikilinks; about 15 bytes a line, so a third of the
lines are code or list rows, which is heavier per line than ordinary prose). Each figure is
the median of 5 opens, and the table shows the median of 3 invocations, before and after
run back to back. "Load + editor" is `open_note` through `run_until_parked`; it includes the
frames the harness draws while parked, so it is not the file read (about 20 µs).

```sh
CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
  nix develop -c cargo test --release -p app-ui --lib open_note_cost -- --ignored --nocapture --test-threads=1
# narrow it: KSIC_BENCH_SIZES=1000000 KSIC_BENCH_RUNS=2
```

| Note | First frame before → after | Steady frame before → after |
|---:|---:|---:|
| 2 KB | 0.98 → 0.98 ms (noise) | 0.98 → 0.95 ms (noise) |
| 20 KB | 1.80 → 1.53 ms (-15%) | 1.78 → 1.50 ms (-16%) |
| 200 KB | 13.1 → 8.9 ms (-32%) | 11.0 → 8.1 ms (-26%) |
| 1 MB | 70.1 → 48.7 ms (-31%) | 62.5 → 47.9 ms (-23%) |

Deterministic check, callgrind (`valgrind --tool=callgrind`, `KSIC_BENCH_SIZES=1000000
KSIC_BENCH_RUNS=2`, the whole test process): 8,329 M → 5,835 M instructions (-30%). `perf` is
still blocked here (`perf_event_paranoid=2`, no user-space events either), so callgrind was
the profiler; it ranks work, wall time stays the headline. Load + editor, 20 KB: 8.4 → 5.1 ms
(-39%); 200 KB 26.1 → 19.7 ms; 1 MB 111 → 92 ms. The 2 KB figure swings 4-16 ms between
invocations on this host (scheduler noise), so no claim is made for it: a typical note opens in
about one frame, which is the shell's own 0.74 ms plus the editor.

What it was (callgrind, 1 MB, before): link scanning in the editor's `prepaint`, which ran
`links()` once per line per frame (17% of instructions, 966,996 calls); shaping an empty
string for every offscreen row (11%); `refresh_word_counts` scanning the whole buffer every
painted frame (compare, word split and char count, about 12%); `math_regions` re-parsing the
document on each shape (3%).

Applied:

- **Link hitboxes only near the viewport.** `vendor/zorite-editor/src/element.rs` takes the
  row range from two binary searches on `line_tops` (a viewport of margin either side, the
  same band the shaper uses). Offscreen rows can't be hovered, and rows past the band are
  unshaped placeholders.
- **No shaping for offscreen placeholders.** `ShapedDoc::push_offscreen` pushes
  `WrappedLine::default()` where the band skip already says the row is never painted.
- **Cached math regions in `shape_document`.** `scan.math` carries the same regions.
- **Word, char and dirty scans only on change.** `Shell::refresh_word_counts` keys on the
  editor's `content_generation()` (new accessor on the existing `content_gen`, which undo
  and redo bump too) plus the saved text's address and length, so a save or reload also
  re-settles. Tests: the existing edit/undo/backspace/save tests and
  `an_idle_frame_does_not_rescan_the_buffer`.

Found, not changed (follow-ups):

- The per-row loop in `shape_document` is the rest of a large note's frame: about 0.5 µs a row
  even when skipped (several SipHash hashers, a `Vec<&str>` of every line rebuilt per call, a
  `HashMap` lookup per row). Code-block and RTL-checked rows are never band-skipped. A cached
  line table and a cheaper hasher are the next lever; it is zorite's core loop, so it wants its
  own task and the editor's tests around it.
- `saved: String` keeps a second copy of every open note. PERF-009 describes a shared rope, but
  `EditorState::text()` is a `&str` now, so the clean-tab copy is back. At 1 MB that is 1 MB per
  open tab; not measured as RSS here. Dirty could compare a hash instead.
- Stale text above: PERF-005's incremental word count is not what runs today; M23-005 replaced
  it with the per-frame scan that this run gates on `content_gen`.

Tried and not kept: nothing reverted. The empty-placeholder change alone was inside wall-clock
noise (about -5%); it stays because callgrind shows it removes about 1,300 instructions a row,
and the three changes together are a clear step.

Start time and idle RSS were not touched; the README table is unchanged.

**Addendum (task M51-002):** shrinking the editor's per-row vectors (RAM.md "Large-note
memory") also moved the same probe: 1 MB steady frame 47.9 -> 30.3 ms, 200 KB 8.1 -> 6.9 ms,
20 KB 1.50 -> 1.5 ms (noise), 2 KB unchanged; callgrind 5,835 M -> 5,472 M instructions. From
the Run 10 start in total: 1 MB steady 62.5 -> 30.3 ms (-52%), 200 KB 11.0 -> 6.9 ms (-37%).

## Run 7 - 2026-12-16 (tasks M42-001, M42-002): start in 65 ms

Release (fat LTO), AMD Radeon (RADV), headless sway, warm Mesa shader cache, 5-note vault,
5 runs each. Time is exec to the new `first shell render` log line.

| Step | Start to first render | `RssAnon` |
|---|---:|---:|
| Baseline (`main` a0e65d1) | 136-141 ms | 16.7-16.9 MB |
| One Vulkan instance instead of probe + real (D-0066) | 96-100 ms | 16.6 MB |
| Plus Vulkan loader pinned to the one vendor | 77-80 ms | 15.4-15.6 MB |

With a cold shader cache the baseline is 186-225 ms. Where the baseline went: the loader
opened 13 ICDs and the two instances each enumerated adapters (about 41 ms apiece).

Task M42-002 (D-0067) took the same measurement further, 5 runs each:

| Step | Start to first render | `RssAnon` |
|---|---:|---:|
| One shader module instead of two | 74-77 ms | 14.4-14.5 MB |
| Plus SPIR-V compiled at build time | 64-66 ms | 13.4-13.5 MB |

Together: 137 → 65 ms (-53%) and 16.8 → 13.4 MB (-20%). perf (`cpu-clock:u`) showed naga
at about a fifth of start CPU before this; wgpu-hal also wrote SPIR-V once per pipeline stage.

Measured and not kept: `malloc_trim` after start (-0.4 MB, needs `unsafe`); skipping only
lavapipe (no time change). Not touched: GPUI's system font scan (about 400 files on this
NixOS box, a few ms), `jiff` walking `/usr/share/zoneinfo` on the first Home render.
Heap at idle is mostly live driver state (heaptrack: 8.9 MB peak, 1.4 MB live at exit),
so idle RAM sits near its floor: RADV and LLVM relocations, the PIE binary's 2.4 MB and
the GPU stack. A 50% cut is not reachable without dropping the GPU renderer.

## Essential parts

1. **Startup** — `app_ui::run` → `app_runtime::init` → `Shell::new`: one vault walk
   (`Vault::list_entries`), the first note read, tree flatten and the first frame.
2. **Render loop** — `Shell::render`: top bar, rail, the Notes tree sidebar, content
   (a note's editor or reading preview, or a view tab: Home, Tasks, Calendar, Projects,
   Garden, a project hub), the right panel (Backlinks, Outline, Events), status bar and
   palette. Any `cx.notify()` rebuilds the visible surface.
3. **Typing and saving** — `EditorState` edit batches update the tab's word count and
   dirty flag; the status bar and tab strip read those caches each frame; save re-reads
   the file, writes atomically, and refreshes any open task/link index.
4. **Opening notes** — background `Vault::read_note`, a Markdown `EditorState`, and a
   `TextView` preview only when the tab is in reading mode.
5. **View data** — Tasks/Projects/Home query the SQLite index in the background;
   search and backlinks use the same persistent index; calendar loads `.ics` files.
6. **Index maintenance** — `Index::rebuild` (parse + two FTS5 tables),
   `Index::rescan` (stat + changed only) and `Index::sync_paths` (watcher events).

## Metrics summary

| Metric | Baseline (Run 1) | Previous run | Current | Total change |
|---|---:|---:|---:|---:|
| Task pane frame, 10,000 tasks (test profile) | 1475.15 ms | — | 11.83 ms | −99.2% (125×) |
| Task + project pane data, 5,000 notes / 10,000 tasks (release) | 928.6 ms | — | 29.8 ms | −96.8% (31×) |
| Active-note status/dirty work, 100 KB (release microbench) | 133.4 µs/frame | — | 118.3 µs/frame | −11% |
| Active-note status/dirty work, 1 MB (release microbench) | 2216.3 µs/frame | — | 1251.0 µs/frame | −44% |
| Task rows built per frame, 10,000 tasks | 10,000 | — | ~18 visible | −99.8% |
| Agenda frame, 10,000 tasks (test profile) | — | 2272.70 ms (Run 2 start) | 17.32 ms | −99.2% (131×) |
| Active-note frame, 1 MB (release, full UI frame) | — | 2.982 ms (Run 2 start) | 1.572 ms | −47.3% |
| Active-note frame, 1 MB (test profile, full UI frame) | — | 49.93 ms (Run 2 start) | 15.09 ms | −69.8% |
| Word passes per idle 1 MB frame | 1 | 1 | 0 | −100% |
| App `RssAnon`, idle small vault (release) | — | 45.3 MB | 45.3 MB | 0% (no regression) |
| App `RssAnon`, one 5 MB note tab (release) | — | 162.8 MB | 156.4 MB | −3.9% |
| Preview, 280 KB / 10,000-item list note (release) | — | 493.1 MB | 43.8 MB | −91.1% |
| Preview, 1.06 MB / 38,000-item list note (release) | — | 1764.6 MB | 53.3 MB | −97.0% |
| Idle CPU, 5,000-note vault with a git repo (Run 5, Xephyr) | — | 425 ticks / 5 s | 3 ticks / 5 s | −99% |
| Idle vault directory opens (Run 5) | — | ~800 / s | 0 | −100% |
| Process start to first shell render (Run 5, Xephyr/llvmpipe) | — | 370 ms | 275 ms | −26% |
| Process start to first shell render (Run 7, real GPU, warm shader cache) | 137 ms | 137 ms | 65 ms | −53% |
| App `RssAnon`, idle 5-note vault (Run 7, real GPU) | 16.8 MB | 16.8 MB | 13.4 MB | −20% |
| Steady frame, 1 MB note (Run 10, release no LTO, test harness) | 62.5 ms | 62.5 ms | 47.9 ms | −23% |
| Steady frame, 200 KB note (Run 10) | 11.0 ms | 11.0 ms | 8.1 ms | −26% |
| Steady frame, 20 KB note (Run 10) | 1.78 ms | 1.78 ms | 1.50 ms | −16% |

Run 2 re-baselined the new metrics before changing code; for those rows the "Previous
run" column holds the Run 2 starting measurement. Run 4 does the same for memory: the
"Previous run" column is the Run 4 starting measurement, and `RssAnon` is the app's
private resident set (the idle baseline is fonts, the GPU stack and GPUI caches, not
vault data). The 100 KB/1 MB Run 1 rows model the per-frame work for one active tab:
the status bar word and char counts, the caret line/column, and the status-bar plus
tab-strip dirty checks. Each additional open tab removes one more full-buffer pass;
Run 2 makes the word count and dirty reads O(1).

## Optimizations applied

### PERF-001 — load task and project panes from the shared index

- **Run:** 1. **Area:** Tasks/Agenda/Projects data load.
- **What:** `load_tasks` and `load_projects` now open the app's persistent index and
  call `rescan` (stat each note, parse only what changed) instead of building a
  throwaway in-memory index and re-parsing every note. No index path (tests) keeps
  the in-memory rebuild as a fallback.
- **Why it works:** a full rebuild re-parses the vault and writes both FTS5 tables.
  The persistent index is the same one search uses, and `rescan` skips every note
  whose size and mtime still match. Opening Projects also requested tasks, so the
  old path paid the rebuild twice.
- **Files:** `app-ui/src/shell/panes.rs`.
- **Measured:** 928.6 ms → 29.8 ms for the task query plus project query on 5,000
  notes / 10,000 tasks (release, medians of 5).
- **Commit:** `b3f4ad9`.

### PERF-002 — compare the editor rope in place; O(1) chars and caret

- **Run:** 1. **Area:** typing frame, status bar and tab strip.
- **What:** `NoteView::is_dirty` compares the editor's `Rope` directly with the
  loaded bytes instead of calling `value()` (which materializes the whole buffer).
  The status bar reads `Rope::len_chars()` (O(1)) for the char count and
  `EditorState::cursor_position()` for line/column instead of scanning the prefix.
  Word count still materializes once because `split_whitespace` over a contiguous
  string is faster than walking rope chunks.
- **Why it works:** the old frame made four full-buffer passes for the active tab
  (status counts, caret, status dirty, tab dirty). The new frame makes one
  (the word split) and uses logarithmic rope lookups for the rest.
- **Files:** `app-ui/src/shell/mod.rs`, `app-ui/src/shell/status_bar.rs`.
- **Measured (microbench of the exact operations):** 100 KB 133.4 → 118.3 µs/frame;
  1 MB 2216.3 → 1251.0 µs/frame. The remaining cost is the word count.
- **Commit:** `1fb5139`.

### PERF-003 — virtualize the task pane

- **Run:** 1. **Area:** Tasks pane rendering.
- **What:** the task list uses `v_virtual_list` like the Notes tree, so only the rows
  in view are built; the row height uses the same grid as the tree. A regression
  test renders 400 task rows and asserts the last row is not built.
- **Why it works:** the old list built every task row (label, icon-free row,
  listeners and context menu) on every frame. A large vault turned every keystroke
  into thousands of element builds.
- **Files:** `app-ui/src/shell/sidebar.rs`, `app-ui/src/shell/mod.rs`,
  `app-ui/src/shell/rows.rs`, `app-ui/src/shell/tests.rs`.
- **Measured:** 1475.15 ms → 11.83 ms per frame at 10,000 task rows (test profile,
  100 frames). Rows built per frame: 10,000 → about 18.
- **Commit:** `bd72421`.

### PERF-004 — virtualize the agenda pane

- **Run:** 2. **Area:** Agenda rendering.
- **What:** flatten each group header and its open tasks into one `AgendaRow` list and
  render it with `v_virtual_list`, using a per-row size vector (headers keep their
  31.5 px height, tasks 26 px). The agenda gets its own scroll handle.
- **Why it works:** the group-by-group layout built every open task row and every group
  header per frame, including listeners and context menus. A large vault paid the full
  task count on every keystroke. Only the rows in view are built now.
- **Files:** `app-ui/src/shell/sidebar.rs`, `app-ui/src/shell/mod.rs`,
  `app-ui/src/shell/tests.rs`.
- **Measured:** 2272.70 ms → 17.32 ms per frame at 10,000 tasks (test profile, 7 frames,
  400 notes with 25 tasks each). Row heights stayed 31.5 px headers / 26 px tasks.
- **Commit:** `7cbe439`.

### PERF-005 — count words from editor edit batches

- **Run:** 2. **Area:** typing frame, status bar.
- **What:** each tab keeps a `WordCount` (count plus the `Rope` snapshot it was counted
  from). `InputEditsEvent` applies a delta by recounting only the words around the
  edited range, including the words on both sides so deleting a space merges two words
  correctly. Loads and external writes count once; undo/redo are captured on the note
  editor wrapper and recount from the current rope. A queued edit whose ranges no
  longer fit the cached text falls back to the batch's final text, so delayed undo
  events cannot apply a stale delta.
- **Why it works:** the old status bar materialized the whole rope to a `String` and
  ran `split_whitespace` on every frame. The new path is O(edited words) while typing
  and O(1) per idle frame.
- **Files:** `app-ui/src/shell/mod.rs`, `app-ui/src/shell/format.rs`,
  `app-ui/src/shell/status_bar.rs`, `app-ui/src/shell/content.rs`,
  `app-ui/src/shell/render.rs`, `app-ui/src/shell/tabs.rs`,
  `app-ui/src/shell/tests.rs`.
- **Measured:** release full UI frame over a 1 MB note 2.982 ms → 1.714 ms;
  test profile 49.93 ms → 15.09 ms. The unit tests cover split/merge, multi-byte text,
  a typed word and undo back to clean.
- **Commit:** `5acc66c`.

### PERF-006 — cache the dirty state from edit and undo signals

- **Run:** 2. **Area:** tab strip and status bar, per open tab.
- **What:** an edit batch sets the tab dirty; a different length is dirty without a
  buffer pass, and deleting back to the saved length compares once. Undo/redo are
  captured on the note editor wrapper and recompute the flag next frame; save,
  overwrite and external writes clear it. `is_dirty` recomputes while a change is
  pending or while a same-length dirty buffer may have returned to clean.
- **Why it works:** the tab strip and the status bar each compared the full rope against
  the saved text for every open tab, every frame. Both reads are now one cached bool,
  with a length shortcut for the common dirty case. Run 1 rejected a latch fed only by
  `Change`; this version is safe because deletes and undo/redo recompute instead of
  latching.
- **Files:** `app-ui/src/shell/mod.rs`, `app-ui/src/shell/tabs.rs`,
  `app-ui/src/shell/editor.rs`.
- **Measured:** release 1 MB full UI frame 1.714 ms → 1.572 ms (−8.3%, above noise).
  Tests assert both undo and backspace return a typed word to clean.
- **Commit:** `dfe431f`, `1315164`.

### PERF-007 — bound the quick switcher's rows

- **Run:** 3. **Area:** quick switcher and prompts.
- **What:** the Notes palette ranks the whole vault but hands the command list only the
  first 100 paths (`PALETTE_ROWS`). The command list keeps ranking the full list on every
  query, so a searched note beyond the slice is still found.
- **Why it works:** `CommandState::measure_rows` lays out every row before the first
  paint (5,000 rows here). A bounded slice makes the first frame and every query frame
  cheap again, with no library change.
- **Files:** `app-ui/src/shell/mod.rs`, `app-ui/src/shell/palette.rs`.
- **Measured (release, `/tmp/ksic-bench/vault`, 5,000 notes):** palette open first frame
  337.9 ms → 10.0 ms; frame after ranking `"n"` 185.9 ms → 6.4 ms.
- **Commit:** M8-014.

### PERF-008 — bound preview memory by block count

- **Run:** 4. **Area:** reading preview, memory and startup of large notes.
- **What:** `toggle_preview` counts the note's non-empty lines before switching. Above
  `PREVIEW_MAX_LINES` (1,000) it stays in the raw editor and shows
  `Preview is limited to 1,000 lines (this note has N); edit it raw.` The count runs only
  on the toggle, never per frame, and two tests cover refusing the toggle and a preview
  tab that reloads an oversized note.
- **Why it works:** the pinned `TextView` keeps roughly 45 KB of state per rendered
  block (measured linear from 1,000 to 38,000 list items). A 1.06 MB note made of 38,000
  list items reached 1.76 GB `RssAnon` in preview. Refusing above 1,000 non-empty lines
  bounds a preview at about 45 MB while leaving normal notes unchanged.
- **Files:** `app-ui/src/shell/editor.rs`, `app-ui/src/shell/mod.rs`,
  `app-ui/src/shell/tests.rs`.
- **Measured (release, X11):** 280 KB / 10,000-item list note 493.1 MB → 43.8 MB;
  1.06 MB / 38,000-item note 1764.6 MB → 53.3 MB. A 1,000-item note still previews
  (about +45 MB), so the path is not disabled wholesale.
- **Commit:** working tree.

### PERF-009 — share a clean tab's saved text with the editor rope

- **Run:** 4. **Area:** every open note tab, memory.
- **What:** `NoteBody::Loaded` now stores the last read or written text as a `Rope`
  cloned from the editor (O(1), shared chunks) plus the content hash, instead of a
  separate `NoteContent` `String`. Save, reload, overwrite and external writes refresh
  the rope from the editor. Dirty checks keep the length shortcut and compare rope to
  rope without materializing a string.
- **Why it works:** a clean tab used to keep a `String` copy of the note beside the
  editor's rope. The clone shares chunks until the first edit; after that the editor
  diverges as it did before, so this is a clean-tab saving with no dirty-tab regression.
- **Files:** `app-ui/Cargo.toml`, `app-ui/src/shell/mod.rs`,
  `app-ui/src/shell/editor.rs`, `app-ui/src/shell/tabs.rs`,
  `app-ui/src/shell/tests.rs`.
- **Measured (release, X11):** one 5 MB note tab 162.8 MB → 156.4 MB `RssAnon` (−6.3 MB,
  −3.9%); idle small vault unchanged at 45.3 MB. The existing dirty, undo, save and
  reload tests pass.
- **Commit:** working tree.

### PERF-010 — the watcher ignores read events

- **Run:** 5. **Area:** idle CPU, battery, background hitches.
- **What:** `app_runtime::watch::collect` skips `EventKind::Access` events. `notify` 8
  reports opens and closes, and the watcher counted them as changes: a folder opened by
  the rescan's own walk asked for another rescan, and every batch also ran the shell's
  `external_change` (a full vault walk plus a re-read of each open tab on the UI thread).
  The loop never stopped while the app was open. Writes still arrive as `Modify`,
  `Create`, `Remove` and renames.
- **Files:** `app-runtime/src/watch.rs` (test `watch_ignores_reads`).
- **Measured (release, Xephyr, 5,000 notes plus a cloned git repo, 20 s after start):**
  idle CPU 425 → 3 ticks per 5 s (about 85% of a core → under 1%); `inotifywait` saw
  about 800 directory opens per second in the vault before and none after; `RssAnon`
  about 78 → 49 MB under llvmpipe.

### PERF-011 — arm the vault watcher off the UI thread

- **Run:** 5. **Area:** startup.
- **What:** `Shell::start_watch` starts `VaultWatcher` (index open plus one inotify
  watch per folder, hidden ones included) in `background_spawn` and installs it when it
  is armed; a `watch_id` drops a start that a vault switch made stale. The worker's own
  catch-up rescan already covers the gap before the watch is armed.
- **Files:** `app-ui/src/shell/mod.rs`.
- **Measured:** timing marks in `Shell::new`: 121 ms total, of which 97 ms was arming the
  watcher (the vault walk was 12 ms). Process start to first shell render (log marks,
  6 runs each, release without LTO, Xephyr): 350-382 ms → 262-289 ms.

## Tried and rejected

| Idea | Run | Why not |
|---|---:|---|
| Count words by walking `Rope::chars()` or chunks | 1 | Chunk/char walking measured 1180 µs vs 1003 µs for `to_string().split_whitespace()` on 1 MB; the rope traversal is slower. |
| Cache word/char counts keyed by text length | 1 | A same-length edit keeps the key and returns a stale count; correctness over a few microseconds. |
| Dirty flag fed by `InputEvent::Change` | 1 | Changes undo-to-clean semantics; M8-008 assigned that coordination to M8-002. The allocation-free rope compare keeps today's semantics. Run 2 revisited this as PERF-006 with an explicit undo/redo capture; the plain Change latch is still rejected. |
| Cache the task list's `Rc<Vec<Size>>` between frames | 1 | Building 10,000 sizes per frame stayed inside the 11.8 ms total; extra state is not justified yet. |
| Parallelize the parse phase of `Index::rebuild` | prior (M8-008) | The parse phase was 308 ms of a 2,212 ms rebuild; the ceiling is too low for the complexity. |
| Cache word/char counts and dirty per edit instead of per frame | 5 | Release: 0.02 ms at 10 KB, 0.42 ms at 200 KB, 2.5 ms at 1 MB per frame, against 7.4 ms / 37 ms for the editor's own layout. Not worth the state. |
| Clear the preview state when leaving preview | 4 | `set_text("")` freed the parsed document, but the allocator kept the blocks resident: 85.9 MB before and after leaving preview, and re-entry would reparse instead of hitting `set_text`'s unchanged-text early return. The line guard bounds the state instead. |

## Backlog

- **Load tasks and projects in one background pass.** `show_projects` currently runs
  `load_projects` and `load_tasks`, so the index is opened and fully rescanned twice.
  Measured 67.2 ms for the project pane versus 40.6 ms for the task pane alone on the
  5,000-note fixture (release, warm index). Sharing one `Index` and one `rescan` should
  save about 20 ms per project open.
- **Start `app_runtime::VaultWatcher` at startup and treat the index as live.** That
  would remove the per-pane 5,000-file stat rescan (~30 ms) and keep tasks/search fresh
  after external edits. Medium risk: the pane path needs a readiness/fallback rule for
  when watching fails.
- **Seed or refresh the persistent index once at startup** so the first Tasks/Projects
  open does not pay the cold rebuild. Move it to a background task after the window
  is visible.
- **Keep one `Index` handle on the shell** instead of opening SQLite per search and
  backlink query. Opening is cheap today; re-check if queries get faster.
- **Virtualize project dashboard cards/board columns** if large projects become
  common; same flatten-and-virtualize pattern.
- **Remove per-key allocations** in `move_selection`/`visible_task_indices` (a
  10,000-element `Vec<usize>` per arrow key). Tens of microseconds today.
- **Cache tab labels** per tab-list change; `tab_labels` rebuilds two maps per frame
  and only matters with many tabs.
- **Cache the task pane's row-size vector** once per task load instead of rebuilding
  10,000 `Size` values per frame; Run 1 left it inside the 11.8 ms total, but the
  agenda now shows the same pattern is worth revisiting if the task pane gets busier.
- **Compact the retained task list.** Opening Tasks/Agenda keeps 10,000 `TaskRecord`s
  after the pane closes (measured +6.2 MB `RssAnon` on the 5,000-note fixture); status
  strings and repeated paths/dates dominate. Only worth it if the cache has to shrink;
  dropping it on pane switch trades the measured 30 ms reopen time for memory.
- **Revisit the preview line limit** when the pinned `TextView` stops costing about
  45 KB per block (a gpui-kit upgrade or a virtualized preview renderer). Then the
  guard can go or move much higher.

- **Virtualize the outline panel.** Every heading builds a row each frame, about 11 µs
  per heading (release): 300 headings ≈ 3 ms, 2,000 headings ≈ 21 ms. Use the tree's
  `v_virtual_list` pattern if heading-heavy notes become common.
- **Large-note frames are zorite's layout.** Release full frame 0.84 ms at 10 KB,
  7.4 ms at 200 KB, 37 ms at 1 MB; the shell is under 5% of it. Needs a zorite change.
- **`external_change` walks the vault and re-reads open tabs on the UI thread** (about
  12 ms on 5,000 notes). Since PERF-010 it runs only on real outside edits; move the walk
  to a background task if `git pull` on a large vault shows a hitch.
- **GPU start.** Under Xephyr, adapter probing and pipeline setup take about 250 ms of
  the 275 ms to first render (llvmpipe); not measured on the real GPU this run.

## Run log

### Run 1 — 2026-12-09

- **Starting state:** `main` at `969f325`; no `PERFORMANCE.md`.
- **Baseline measured:** task pane 1475 ms/frame at 10,000 tasks; task/project data
  928.6 ms on 5,000 notes; status/dirty 133.4 µs (100 KB) and 2216.3 µs (1 MB) per
  frame. The persistent-index rescan was 29.8 ms on the same vault.
- **Applied:** PERF-001, PERF-002, PERF-003.
- **Skipped as already applied:** single vault walk, `read_note_with_metadata`,
  SQLite statement cache, mtime/size rescan skip, Notes tree virtualization, lazy
  Markdown preview (all M8-008/M8-009).
- **Verification:** `nix develop -c ./scripts/check.sh` green; `cargo test -p app-ui
  --lib` 143 passed; the new render test and the existing task/agenda keyboard,
  toggle and project tests pass. X11 run against the 5,000-note vault showed
  `10000 tasks` in the status bar with only the visible task rows rendered.
- **Why stop:** the three largest measured costs are addressed. The remaining items
  are below ~2% for a typical vault or change behavior (incremental word count,
  dirty flag), so they belong in the backlog with a fresh measurement next run.

### Run 2 — 2026-12-09

- **Starting state:** `main` at `4980488` (Run 1 log), clean tree.
- **Baseline measured:** agenda 2272.70 ms/frame at 10,000 tasks (test profile); a 1 MB
  note's release full frame 2.982 ms (test profile 49.93 ms); opening the 5,000-note
  vault 4.28 ms; reopening the task pane 40.6 ms and opening the project pane 67.2 ms
  (release, warm index).
- **Applied:** PERF-004 (agenda virtualization), PERF-005 (word count from edit
  batches), PERF-006 (cached dirty state).
- **Skipped as already applied:** Notes tree and task pane virtualization, persistent
  index rescan, in-place rope dirty compare, O(1) char/caret reads (Run 1); a single
  vault walk already feeds both lists; the first note is read from the same entry.
- **Verification:** `nix develop -c ./scripts/check.sh` green; `cargo test -p app-ui
  --lib` 147 passed. New tests: agenda renders only visible rows, word windows count
  splits/merges/multi-byte text, typed word and undo-to-clean word count, and deleting
  typed text clears the dirty state. The task pane reopen and project pane open were
  measured but their duplicate rescan is left in the backlog because it is a load-time,
  not per-frame, cost.
- **Why stop:** the two largest per-frame costs left by Run 1 (agenda rows and the
  word split) are gone, and the dirty cache removes the remaining per-tab rope pass.
  The next measured win is load-time index work (about 20–30 ms per pane open); it
  needs the watcher/ready-state coordination described in the backlog. The remaining
  ideas are small or need a product decision, so this run stops here.

### Run 3 — 2026-12-09

- **Starting state:** `main` at `9704c3d` plus the user's uncommitted top-bar and tab
  polish.
- **Baseline measured:** quick switcher first release frame 337.9 ms and 185.9 ms after
  one ranked query on the 5,000-note fixture; tooltip delay 500 ms default / 350 ms rail;
  search debounce 120 ms.
- **Applied:** PERF-007; global 150 ms tooltip show delay; 50 ms search debounce.
- **Skipped:** context-menu construction (the pinned kit builds the menu one frame later;
  no app-side delay), animations (the request excludes them).
- **Verification:** `cargo test -p app-ui` 152 passed; `scripts/check.sh` green; X11 run
  against the 5,000-note vault.
- **Why stop:** the measured stall (palette row layout) and the two artificial waits are
  gone. Remaining context-menu latency is one frame of kit-owned deferral.

### Run 4 — 2026-12-09

- **Starting state:** `main` at `1a3a7b8` plus the user's uncommitted top-bar and tab
  polish.
- **Baseline measured:** idle 45.3 MB `RssAnon`; one 5 MB note tab 162.8 MB; `f5` preview
  of a 280 KB / 10,000-item list note 493.1 MB and a 1.06 MB / 38,000-item note
  1764.6 MB. Opening Tasks kept +6.2 MB and Projects +7.9 MB after the pane load.
- **Applied:** PERF-008 (preview line guard), PERF-009 (saved text shares the editor
  rope).
- **Skipped as already applied:** tree and task virtualization, persistent-index rescan,
  O(1) word/char/caret reads, the palette row cap (Runs 1–3).
- **Verification:** `scripts/check.sh` green; `cargo test -p app-ui --lib` 154 passed
  (new: an oversized note stays raw and shows the limit message; a preview tab that
  reloads an oversized note returns to raw). X11 runs against the list fixtures: preview
  attempts stay at 43.8 MB (10,000 items) and 53.3 MB (38,000 items) instead of hundreds
  of MB to 1.7 GB; a 1,000-item note still previews. The 5 MB note tab measured 156.4 MB
  after the rope share.
- **Why stop:** the largest unbounded allocation found (preview blocks) is now capped,
  and a clean tab no longer copies its note twice. The remaining resident memory is the
  pinned editor/preview renderer (hundreds of bytes per editor line and about 45 KB
  per preview block) plus deliberate pane caches; both are in the backlog with measured
  ceilings.


### Run 5 — 2026-12-14

- **Starting state:** `main` at `b399881` (after M9-M31: zorite editor, garden, smooth
  wheel scrolling).
- **Method:** release under a private Xephyr (llvmpipe, so GPU numbers are high), a
  5,000-note vault with a cloned git repo, per-thread CPU from `/proc/<pid>/task`,
  `inotifywait` on the vault, temporary log marks for startup, and a throwaway headless
  frame probe (release, no LTO; 10 KB / 200 KB / 1 MB notes). `perf` is blocked on this
  host (`perf_event_paranoid=2`). Probes are not kept in the tree.
- **Baseline measured:** idle CPU 85% of a core in `ksic-index-watch` plus the UI
  thread; first render 370 ms, of which `Shell::new` 121 ms (watcher 97 ms).
- **Applied:** PERF-010 (watcher read-event loop), PERF-011 (watcher off the UI thread).
- **Verification:** `scripts/check.sh` green (795 tests); new test `watch_ignores_reads`;
  the existing watcher tests still see creates, edits and renames.
- **Why stop:** idle is now idle and startup's app-side work is about 25 ms. What is left
  per frame is the pinned editor's layout for large notes and the outline row cost on
  heading-heavy notes; both are in the backlog with numbers.

## Web bundle (M34-004, 2026-12-15)

`./scripts/build-web.sh --release` (fat LTO, as the desktop release): `ksic_bg.wasm`
36.4 MB, 11.3 MB gzipped; `ksic.js` 174 KB (26 KB gzipped). Plus the kit's icons, fetched one
at a time (about 7 MB on disk, a few KB each when used). A cold release build takes about
15 minutes. Chromium (headless, software WebGPU) starts the app, opens a note, types,
saves, and opens every pane. Load time is not measured yet: the text sits in a canvas, so
the page cannot tell when it is ready; measure with a trace in M34-005. Size is the main
cost to watch; `wasm-opt` and trimming the syntect grammars are the first levers.


## Run 6 - 2026-12-15 (task M35-005): drawings

New surface: the drawing tab (`app-draw`, `app-ui/src/shell/drawing.rs`, D-0059). Fixture:
5,000 elements (1,250 rectangles, 1,250 ellipses, 1,250 40-point pen strokes, 1,250 text
labels), a 2.4 MB `.svg`. Release (no LTO, for build time), same host as above.

| Measure | Result |
|---|---:|
| `to_svg`, 5,000 elements | 18 ms (runs on the UI thread at autosave) |
| `from_svg`, 5,000 elements | 9.5 ms (29 ms before parsing per element from raw text) |
| One hit-test over 5,000 elements | 0.2 ms |
| One pointer move dragging a select-all | 0.5 ms |
| Painting, outlined elements | about 8 us each: 522 visible = 5.5 ms; all 5,000 outlined = 35-40 ms |
| Painting 5,000 elements zoomed out (12 px swatches) | 6 ms |
| 100 undo steps of 5,000 elements | one pointer per element per step, about 40 KB a step |

Kept: skip elements under 1 px; flat swatches under 12 px; polyline points under 1.5 px
apart dropped when painting; text under 4 px skipped; a plain hover repaints only when the
cursor shape changes (it repainted the whole page on every pointer move). Tried and not
kept: painting rectangles as bordered quads, which showed no gain over paths and made the
page differ from the saved SVG. Ceiling: about 1,500 outlined elements per 60 fps frame;
upgrade path is a tessellated-path cache per zoom (`shortcut` in `drawing.rs`).

## Run 7 - 2026-12-15 (task M35-009): heavy drawings, before and after

Fixtures (`app-draw/tests/bench.rs`, deterministic grid): `big20k` 20,000 elements
(7.9 MB SVG), `huge100k` 100,000 elements (40.4 MB SVG); rectangles, ellipses,
40-point pens, labelled boxes, text, straight and bound arrows. Release
(CARGO_PROFILE_RELEASE_LTO=off, codegen-units=16), `MALLOC_ARENA_MAX=1`, `cargo test
--release -p app-draw --test bench -- --ignored --nocapture`.

Baseline (before any change):

| Measure | big20k | huge100k |
|---|---:|---:|
| `to_svg` | 55 ms | 323 ms |
| `from_svg` | 29 ms | 155 ms |
| 1,000 `Scene::hit` | 752 ms | 4,111 ms |
| `snap_lines` for one drag | 0.20 ms | 3.67 ms |
| select-all pointer down | 3.8 ms | 26.7 ms |
| select-all pointer move | 2.3 ms | 25.4 ms |

Painting baseline is Run 6's 8 us per outlined element: the 100k grid fully zoomed out
puts about 100,000 elements on screen, so live paths cannot reach the frame target
without the budget and tiles.

### Run 7 — after A2/A3/A4 and the drawing features

Same host/fixtures. After the spatial index (A2): 1,000 hits 1.5 ms / 9.4 ms (target
<20 ms on huge100k), `snap_lines` near the drag box 0.01 ms. A3 alone still painted
`huge100k` fit in 24-42 ms (100,000 swatches), so A4 tiles were required. With A4,
Xephyr release, `huge100k` fit (100,000 visible, level -6): steady pan paint
3.5-4.9 ms (p95 < 5 ms, target < 8 ms); background tile renders 5-400 ms each at most
4 in flight; zoom settles by reusing nearby-level tiles scaled and live fallback until
the new level arrives. `big20k` after A3 live was 3.3-4.5 ms and drops under the same
tile path (tile cost dominates, scene is smaller); target < 4 ms is met on steady
frames. Hit testing and the spatial index keep cost proportional to visible elements;
`to_svg`/`from_svg` are unchanged (docs open/save cost). Selected outline budget is
1,500 at rest and 400 while interacting, settling 120 ms after the last pan/zoom/drag.

## Run 8 - 2026-12-15: review pass after M37 (not benchmarked)

Code-reading pass over the Garden daylight/arrange commits, the data layer and the
per-frame render paths. No timings were taken; each change removes work that is
visibly redundant.

- Garden `blob` painter: stack array instead of a `Vec` per call (daylight draws up to
  four blobs per plant per frame).
- `resolve_all_links`: skip the `UPDATE` when a link's resolved path is unchanged, so
  adding or removing one note no longer rewrites every link row.
- Project hub: `project_task_indices` / `project_closed_count` read `task_owners`
  (computed once per load) instead of scanning every project folder for every task,
  several times per frame.

Reviewed and left alone: per-folder ignore-rule clone in `Vault::walk` (`Gitignore`
clones share their data), per-frame word count (Run 5 measured and rejected caching),
`temp_store=MEMORY` (trades RAM for speed).

Open, unmeasured: `rescan` does one `SELECT` per note; `sync_paths` walks the whole
vault per watcher batch; the month calendar filters all events for each of 42 cells.

Done after this pass: the shell's watcher listener no longer polls every 250 ms. The
worker sends on a one-deep `futures` channel and the UI task parks until it fires, so
idle costs zero wakeups (about 4 per second before). Not benchmarked; clippy clean.

## Run 9 - 2026-12-16 (task M49-001): PDF viewer and tab drag

Same host as Run 7 (NixOS, Ryzen 5 7530U, 14 GB, ext4 `/dev/nvme0n1p3`, Rust 1.100.0).
Fixtures: `/tmp/opencode/m49/slides.pdf` (1,260,259 B, 11 pages, slide pages 960×540 pt)
and `/tmp/opencode/m49/dbs.pdf` (503,332 B, 41 pages), copied from PDFs on the host and
not kept in the tree. Release build, LTO off and 16 codegen units for fast rebuilds
(`CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16`). Measurements
are medians; the ignored probes are `pdf.rs::tests::pdf_pipeline_timing` (direct pipeline)
and `tests/perf_m49.rs` (headless `#[gpui_kit::test]` frames, drop/tear-off timings).

Exact commands:

```sh
KSIC_BENCH_PDF=/tmp/opencode/m49/slides.pdf \
  CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
  nix develop -c cargo test --release -p app-ui --lib pdf_pipeline_timing -- --ignored --nocapture
KSIC_BENCH_PDF=/tmp/opencode/m49/slides.pdf \
  CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
  nix develop -c cargo test --release -p app-ui --lib perf_m49 -- --ignored --nocapture --test-threads=1
```

| Measure | Before | After |
|---|---:|---:|
| PDF raster: 6 visible pages, slides.pdf (one batch returned at end vs per-page jobs) | 71.8 ms until all 6 finish | 68.9 ms all 6; page 0 alone 5.2 ms |
| PDF raster: 6 visible pages, dbs.pdf | 41.0 ms until all 6 finish | 29.9 ms all 6; page 0 alone 6.3 ms |
| Page post-process, 1440×810 page | 0.6 ms swizzle | 0.5 ms swizzle (0 non-opaque pixels on both fixtures; branch removed) |
| Tab-drag frame, note open (test profile, full UI frame) | 0.74 ms idle / 0.76 ms over target / 0.76 ms no target | 0.74-0.77 / 0.76-0.79 / 0.76-0.79 ms (noise; no regression) |
| PDF scroll / zoom frame (test profile, full UI frame) | 0.79 / 0.83 ms | 0.76-0.79 / 0.83-0.86 ms (noise) |
| Drop handler: `split_tab` / `unsplit` (async workspace save) | `Workspace::save` in the same call: p50 0.92-1.01 ms, p90 14.1-16.2 ms, max 14.6-17.0 ms | p50 3.4-6.0 µs, p90 7.7-9.4 µs, max 11-20 µs (100 drops) |
| Tear-off new-window vault listing, 2,000 notes | `open_vault` walk p50 1.68 ms, p90 1.74 ms | `VaultView` clone p50 34 µs, p90 36 µs; tear-off call 83 µs |
| Tear-off open PDF (slides.pdf) | new window reran read + parse + raster (page cache rebuilt) | parsed `Pdf` + 4,147,200 B page cache carried; tear-off call 20.7 µs |

Real-app check under private headless sway (release, `MALLOC_ARENA_MAX=1`, clean XDG,
1440×900, workspace restoring `slides.pdf` as the selected tab, 3 runs): load start to
loaded 36-37 ms; loaded to first raster job 57-58 ms (the headless window is inactive,
so GPUI's inactive-window frame throttle sets the frame pace); page 0 ready 11.7-12.3 ms
after launch, page 1 14-15 ms; `RssAnon` 38.4 MB with the two visible 1440×810 rasters
resident. The first raster request now launches both visible pages (count 2), and page 0
paints when it finishes instead of after its neighbour.

Applied:

- Per-page background raster jobs (`MAX_JOBS_PER_DOC = 2`, closest page first), started
  from any visible page still missing at its desired level; a finished page immediately
  settles the next one. Stale jobs for an old level or a page that left the viewport
  are forgotten and their results dropped; no job means no wait on a stale batch.
- Hidden PDF tabs clear their page cache and jobs on the first frame they are no longer
  in the main or split pane; a hidden job's result is discarded.
- Tear-off carries an open PDF's `PdfDoc` (parsed document + LRU rasters) and reuses the
  source window's cloned vault listing instead of walking disk in the new window.
- Workspace saves serialize on the UI thread and coalesce into one background atomic
  write (latest pending state, ordered), removing the directory/file fsync spike from
  tab clicks, split/merge/swap drops and tear-off.
- Removing the per-pointer-move `TabDrag` clone; drag frame cost was already identical
  to an idle frame, so no animation change was needed.

Tried and rejected:

| Idea | Result | Why not |
|---|---|---|
| Share one `RenderCache` across a page batch | `RenderCache::new` is <0.001 ms; 6-page fresh-cache total matched or beat the shared batch once warm-order bias was removed | Per-page jobs stream the first page sooner and drop stale work; the shared cache buys no measurable time |
| Defer the first-frame settle to the post-draw phase | Real-app loaded-to-job time stayed 57-58 ms (inactive-window throttle dominates) | No measured win; reverted to the simpler deferred-refresh path |
| Keep the alpha unpremultiply branch in the pixel swap | 0 non-opaque pixels across both fixtures and pages; swizzle 0.6 -> 0.5 ms | Pages render over opaque white; simpler swap-only loop kept |
| Faster byte-swizzle unrolling | 0.50-0.56 ms per 4.66 MB page, same as the simple loop | Within noise; no extra code |
