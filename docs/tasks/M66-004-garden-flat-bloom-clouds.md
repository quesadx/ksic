---
id: M66-004
title: Garden style - flat plants, bloom and cloud shadows
phase: M66
status: doing
depends_on: []
branch: task/M66-004-garden-flat-bloom-clouds
---

## Goal

The Garden reads as flat as the rest of the app and a little softer: plants and trees are
solid fills with no lit copies or stacked rings, shadows are darker than what they fall on
at every hour and on every theme, fresh flowers glow with a soft bloom, and cloud shadows
drift over the ground with the wind. All of it costs little enough per frame that the
Garden's frame budget and the app's idle numbers do not move.

## Context

- The user (2026-12-23): remove the gradients on the plants so the style matches the app a
  little more; add bloom and cloud shadows, cute, non-intrusive and polished; optimized and
  lightweight; better colours, shadows and overall style.
- `docs/DESIGN.md` Garden, Garden daylight and Garden wind paragraphs; Motion ("Ambient").
- Code: `app-ui/src/shell/garden.rs` (`paint`), `garden/marks.rs`, `garden/flowers.rs`,
  `garden/wind.rs`, `garden/legend.rs`, `shell/daylight.rs`.
- Seen under Xephyr before the change (2026-12-23): heads carry a lighter "lit" copy and
  leaves alternate two greens (a two-step gradient); every shadow is two stacked
  translucent rings; on the dark theme a shadow is *lighter* than the ground (the hour's
  shade tone at 30% brightness over a ground at about 15%); tree canopies are translucent,
  so the trunk shows through them.
- Performance: PERFORMANCE.md Run 28 (`garden_scale_cost`), Run 17 (the wind loop).

## Scope

In (`app-ui` only):

- Flat plants: a head is its silhouette and its centre (no lit copy); leaves take the
  stem's green; trees and pines are one opaque fill each (no sunlit patch, no lit half,
  no see-through trunk).
- Shadows: one flat layer under each plant, tree and bed, in a colour darker than the
  ground (a multiply of the ground by the hour's shade tint), every hour, both built-in
  themes.
- Bloom: a soft glow behind fresh, undimmed flower heads big enough to show, stronger as
  the light falls; GPUI's blurred shadow primitive, no new texture or pass.
- Cloud shadows: a few soft shapes on the ground that drift along the day's wind; dead
  air (wind off, reduced motion, the welcome preview, the Legend) has a clear sky; none
  at night.
- Tests for the rules above; DESIGN.md; PERFORMANCE.md run; README screenshots.

Out:

- Bed slab shading (three faces are form, not a gradient) and the arrange grid.
- A GPU post-process pass (true bloom over the whole frame): not in this stack.

## Acceptance criteria

- [ ] No lit copy on heads, one leaf tone, flat trees; a head paints two paths, not three,
      and the bound on plant paths a frame is pinned by a test.
- [ ] A shadow darkens what it falls on at every hour on the dark and light themes (test).
- [ ] Bloom: only fresh, undimmed heads at or above the rich size glow; tested.
- [ ] Clouds: a pure function of the date and the clock, drift along the wind, none in dead
      air or at night, a bounded number per frame; tested.
- [ ] `garden_scale_cost` before and after (5,000 notes, median of 5), recorded in
      PERFORMANCE.md; idle numbers not touched (no startup, timer, thread or cache change).
- [ ] UI evidence under Xephyr: day, golden hour, dusk, night, light theme; README
      screenshots refreshed.
- [ ] DESIGN.md describes the new marks; `./scripts/check.sh` passes.

## Verification

```
nix develop -c cargo nextest run -p app-ui garden daylight
KSIC_BENCH_NOTES=5000 KSIC_BENCH_FOLDERS=100 CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
  MALLOC_ARENA_MAX=1 cargo test --release -p app-ui --lib garden_scale_cost -- --ignored --nocapture --test-threads=1
scripts/ui.sh up; the Garden at each hour; shot
scripts/screenshots.sh garden
nix develop -c ./scripts/check.sh
```

## Log

- 2026-12-23 agent: started; before shots under Xephyr at day, golden hour and night (dark)
  and day and dusk (light).

## Result
