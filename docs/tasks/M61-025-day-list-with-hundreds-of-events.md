---
id: M61-025
title: A day with hundreds of events: the Day list and the week columns
phase: M61
status: todo
depends_on: []
branch: ""
---

## Goal

A calendar with 100 daily series puts 170 events on a day. The Day panel builds every row each frame
(`day_event_row` + `item_row_stacked`, which measures text: about 80 us a row) and each week column builds
every pill (about 20 us), so a steady month frame costs 17 ms and a week frame 48 ms against a 1.3 ms empty
month. Keep both under a frame (16.7 ms) at 170 events a day.

## Context

PERFORMANCE.md Run 27 part 1, the 5,500-file fixture (`KSIC_BENCH_EVENTS=5000`): steady month frame 17.1 ms,
week 48.2 ms, empty month 1.26 ms. A realistic day (3-20 events) is 1.3-4 ms, so this is the ceiling, not the
daily case. The month cell is already capped at three pills and `+n`. The Day list rows have two heights
(one line, or stacked when the title and meta do not fit), which is why they are not a `uniform_list`.

## Scope

In:

- Window the Day list and the week columns: build only the rows in view (measure the stacked rows once per
  width and cache the height), or cap a week column like a month cell (`+n`, the Day panel has the rest;
  a behaviour change, so ask first).
- Tests: a day with 200 events renders a bounded number of rows and keyboard navigation (`day_list_key`)
  still reaches the last one.

Out: month cell behaviour, the event form.

## Acceptance criteria

- [ ] `calendar_scale_cost` at `KSIC_BENCH_EVENTS=5000`: steady month frame under 8 ms, week under 16 ms.
- [ ] The 330-file numbers are no worse (month 3.7 ms, week 2.4 ms).
- [ ] `./scripts/check.sh` passes.

## Verification

```
KSIC_BENCH_EVENTS=300,5000 cargo test --release -p app-ui --lib calendar_scale_cost -- --ignored --nocapture --test-threads=1
nix develop -c ./scripts/check.sh
```

## Log

## Result
