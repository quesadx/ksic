---
id: M61-024
title: ICS import and export leave the UI thread (with a busy state)
phase: M61
status: todo
depends_on: []
branch: ""
---

## Goal

Importing a 500-event `.ics` freezes the window for 355 ms and a 5,000-event one for 13-16 s; exporting 5,000
events is 78 ms. Both run inline in `Shell::import_ics` / `export_ics` (`shell/calendar.rs`). Run the import in
`background_spawn` and show a busy state, so no import blocks a frame; keep every write atomic and the report
the same.

## Context

PERFORMANCE.md Run 27 part 1 (`calendar_file_scale_cost`, ignored probe in `shell/tests/calendar_perf.rs`):
the import is 0.7 ms a resource at 500 events and 3.2 ms at 5,000, and it is the disk: each new resource is a
temp file, `fsync`, hard link, directory `fsync` (`store::atomic_create`). A Python probe of just that
sequence on this NVMe/ext4 reads 1.2-1.9 ms a file plus 0.7 ms for the directory sync, so there is no CPU left
to remove; the file sync stays (atomic writes are non-negotiable). Open questions for this task: syncing the
directory once at the end of an import instead of once per file (new entries only, never a replaced file; a
crash loses at most entries the report had not yet shown), and writing the resources from two threads.

## Scope

In:

- `import_ics` and `export_ics` run off the UI thread under a generation guard; the palette shows
  `Importing…` (muted, `Role::Status`) and ignores a second Enter while it runs. Errors keep the palette open
  as today.
- Tests: the existing import/export tests still pass with `run_until_parked`; a second submit while busy does
  nothing; closing the vault mid-import drops the result.
- Measure the directory-sync batching on the 5,000-event import before keeping it.

Out: the import format, the report text, VTODO handling.

## Acceptance criteria

- [ ] The UI-thread cost of `import_ics` is under one frame for 5,000 events (the work is in the background).
- [ ] The 5,000-event import time is recorded before and after any change to its writes.
- [ ] `./scripts/check.sh` passes.

## Verification

```
KSIC_BENCH_FILE_EVENTS=500,5000 cargo test --release -p app-ui --lib calendar_file_scale_cost -- --ignored --nocapture --test-threads=1
nix develop -c ./scripts/check.sh
```

## Log

## Result
