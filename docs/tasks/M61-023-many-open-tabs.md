---
id: M61-023
title: Thirty open tabs cost every frame 1.3 ms and up to 150 KB each
phase: M61
status: todo
depends_on: []
branch: ""
---

## Goal

With 30 note tabs open a steady frame costs 2.2-2.5 ms against 0.94 ms with one (+1.3 ms), and switching a tab with its
frame costs 2.2-2.3 ms (one early run read 4.0 ms at 5,000 notes). The tab strip builds every tab (label, aria text, drag payload, listeners, a close
button with a tooltip) on every frame, about 50 us a tab, and the 30 tabs held 4.2-4.7 MB of `RssAnon`
beyond the vault. Make a frame's tab cost proportional to the tabs on screen and a background tab cheap in
memory.

## Context

PERFORMANCE.md Run 26 part 3 (`tree_scale_cost`, ignored probe `shell/tests/tree_perf.rs`). `tab_strip` in
`shell/tabs.rs`, `settle_strip` and `next_plan` in `shell/strip.rs` (`next_plan` searches the previous plan
per tab, quadratic in the tab count), `tab_labels` in `shell/format.rs` (two maps per frame). A hidden note
tab keeps its `EditorState` (rope, per-row caches, a second copy of the saved text): measure what one costs
before deciding between dropping a hidden tab's caches and a virtual strip.

## Scope

In:

- Measure per-tab bytes with `RssAnon` (1, 10, 30 tabs; 200 KB notes too) and per-tab frame time.
- Cache the strip's per-tab elements between frames when nothing about a tab changed, or build only the
  visible tabs plus the selected one; keep the motion figure (`motion.rs`) and the tests of M48 and M50.

Out: tab behaviour and look.

## Acceptance criteria

- [ ] 30 tabs: steady frame within 0.5 ms of one tab; tab switch with frame under 2 ms.
- [ ] Memory per background tab recorded, and reduced if a cache is found.
- [ ] `./scripts/check.sh` passes.

## Verification

```
KSIC_BENCH_NOTES=5000 cargo test --release -p app-ui --lib tree_scale_cost -- --ignored --nocapture --test-threads=1
nix develop -c ./scripts/check.sh
```

## Log

## Result
