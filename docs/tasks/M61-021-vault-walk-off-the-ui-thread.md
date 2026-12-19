---
id: M61-021
title: The vault walk leaves the UI thread (open and reload at 50,000 notes)
phase: M61
status: todo
depends_on: []
branch: ""
---

## Goal

Opening a 50,000-note vault takes 52 ms on the UI thread before the first frame (12.6 ms at 5,000) and every
`reload_tree` (a created, renamed, moved or trashed entry, or an outside change) blocks it for 41 ms (4.2 ms
at 5,000). The walk (`Vault::list_entries`, 34 ms at 50,000) and the tree rebuild (`rebuild_tree`, 6.9 ms)
run inline. Keep both under one frame (16 ms) at 50,000 by running the walk in `background_spawn` and
applying the result under a generation guard.

## Context

PERFORMANCE.md Run 26 part 3: `tree_scale_cost` (ignored probe in `shell/tests/tree_perf.rs`). The tree is
already virtualized (a frame is 1.0-1.2 ms at 50,500 rows). `reload_tree` in `shell/tree.rs` is called
synchronously by `create_note`, `rename_entry`, `move_entry`, `trash_entry` and `external_change`, and each
expects the lists and `selected` index to be current on return; that is why it was not moved in M61-002.
`toggle_folder` at 50,000 costs 11 ms (`rebuild_tree` plus a frame): splice the rows of one folder instead
of flattening the vault, or cache the row strings.

## Scope

In:

- Callers that need the new list at once (create, rename) apply the entry they know about to the lists
  first, then let the background listing confirm it.
- `rebuild_tree` reuses the row `SharedString`s, or a folder toggle splices rows.
- Tests: a rename and a create followed at once by `open_note` still land on the right note; a stale listing
  (a newer reload started) is dropped.

Out: tree behaviour, drag, motion.

## Acceptance criteria

- [ ] `tree_scale_cost` at 50,000: `reload_tree` call under 16 ms on the UI thread, shell open under 25 ms,
      `toggle a folder` under 8 ms; the 5,000-note numbers no worse.
- [ ] `./scripts/check.sh` passes.

## Verification

```
KSIC_BENCH_NOTES=5000,50000 cargo test --release -p app-ui --lib tree_scale_cost -- --ignored --nocapture --test-threads=1
nix develop -c ./scripts/check.sh
```

## Log

## Result
