---
id: M61-027
title: The theme picker's first frame is 9-10 ms, it was 5 ms in Run 21
phase: M61
status: todo
depends_on: []
branch: ""
---

## Goal

`theme_picker_cost` reads "open picker + first frame" 9.3 ms (median of 15) on `main` and on the M61-005
branch (9.87 ms on `main`), against 5.1 / 4.9 ms in PERFORMANCE.md Run 21. It is inside a frame (16.7 ms), so
it was not a budget miss in M61-005, but it doubled without a recorded cause: the reference frame with no
palette also moved (0.73 ms against 0.54 ms), which is host drift for part of it and not for the rest.
Find what moved and bring the open back to about 5 ms.

## Context

PERFORMANCE.md Run 27 part 2 and Run 21. Probe: `theme_picker_cost` (ignored, `shell/tests/themes.rs`).
Suspects to bisect with that probe: the two themes added in M57 (375 now), the M61-001 font-database
change, the vendored `gpui-pre-wgpu` patches of M61-009, a changed `gpui-kit` list measure.

## Scope

In:

- `git bisect` between the Run 21 commit and `main` on `theme_picker_cost`, release test profile.
- A fix, or a recorded cause if it is the host.

Out: a windowed list in the kit (needs an ADR, see Run 21's rejected table).

## Acceptance criteria

- [ ] The cause is named with the commit or the host measurement.
- [ ] If code: open + first frame at or under 6 ms, other rows no worse.
- [ ] `./scripts/check.sh` passes.

## Verification

```
CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 nix develop -c cargo test --release -p app-ui --lib theme_picker_cost -- --ignored --nocapture --test-threads=1
nix develop -c ./scripts/check.sh
```

## Log

## Result
