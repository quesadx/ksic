---
id: M61-026
title: The calendar and the reminder poll skip files that did not change
phase: M61
status: todo
depends_on: []
branch: ""
---

## Goal

Every Home open, calendar tab open, event save and the 30-second reminder poll re-reads and re-parses every
`.ics` file. At 5,500 files that is 55 ms of read and parse inside a 200 ms background load and inside the 69 ms
reminder scan (4 ms at 330 files). The event picker and a click that arrive before the calendar loaded read it
on the UI thread (`ensure_calendar_loaded`: 10 ms at 330 files, 200 ms at 5,500). Make an unchanged file cost
a `stat`, and keep the files the only truth.

## Context

PERFORMANCE.md Run 27 part 1. Ideas, none measured yet: a per-file cache keyed by (name, length, modified
time) holding the decoded events or the alarm schedule, dropped on any difference (the hash the store already
uses for writes stays the conflict check); a raw `contains("VALARM")` test on the file text before parsing in
the reminder poll (a parse is about 10 us a file; the read is 1-2 us); moving `ensure_calendar_loaded` to the
background with a `Loading` state.

## Scope

In:

- A cache that can only miss, never serve a changed file: a rewrite inside the same second with the same
  length must still be seen (compare the mtime in nanoseconds, or fall back to the hash).
- Tests: edit, add, delete and touch a file between two loads; a same-length rewrite.
- Record the idle CPU of the poll at 330 and 5,500 files before and after.

Out: the 10,000-per-series cap, import and export.

## Acceptance criteria

- [ ] Reminder scan at 5,500 files under 20 ms; load under 120 ms there; 330-file numbers no worse.
- [ ] `./scripts/check.sh` passes.

## Verification

```
KSIC_BENCH_EVENTS=300,5000 cargo test --release -p app-ui --lib calendar_scale_cost -- --ignored --nocapture --test-threads=1
PERF_CALENDAR=330 scripts/perf.sh 5
nix develop -c ./scripts/check.sh
```

## Log

## Result
