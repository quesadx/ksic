---
id: M66-004
title: Garden style - flat plants, bloom and cloud shadows
phase: M66
status: done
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

- [x] No lit copy on heads, one leaf tone, flat trees; a head paints two paths, not three,
      and the bound on plant paths a frame is pinned by a test.
- [x] A shadow darkens what it falls on at every hour on the dark and light themes (test).
- [x] Bloom: only fresh, undimmed heads at or above the rich size glow; tested.
- [x] Clouds: a pure function of the date and the clock, drift along the wind, none in dead
      air or at night, a bounded number per frame; tested.
- [x] `garden_scale_cost` before and after (5,000 notes, median of 5), recorded in
      PERFORMANCE.md; idle numbers not touched (no startup, timer, thread or cache change).
- [x] UI evidence under Xephyr: day, golden hour, dusk, night, light theme; README
      screenshots refreshed.
- [x] DESIGN.md describes the new marks; `./scripts/check.sh` passes.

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
  and day and dusk (light). Pinned `garden_scale_cost` to noon (it read the clock, so its
  light depended on when it ran) and measured the base: idle frame 1.59 ms, windy 1.59 ms,
  zoomed out 2.25 ms, carry 2.94 ms (5,000 notes, median of 5).
- 2026-12-23 agent: flat marks. A head is its silhouette and its centre (rose and lily a
  pale centre, the sunflower's yellow kept lighter than the petals; the sunflower a dark
  disc); leaves take the stem's green; crowns and pines are one opaque fill mixed into the
  ground, on a bark trunk from the theme's red and yellow. Shadows: one flat layer, the
  ground at 30% of its light tinted by the hour (they were the hour's tone at 30%
  brightness, lighter than a dark theme's ground: pale pools). Under Xephyr the first cut
  showed a dark notch where each leaf met its stem: one batch filled by the even-odd rule
  cuts a hole where two of its shapes cross (already there on the right-hand leaves);
  batches now fill non-zero and every shape winds clockwise (a test holds it).
- 2026-12-23 agent: bloom (a blurred disc behind fresh, undimmed heads of 5.4 px and up,
  `paint_drop_shadows`) and cloud shadows (a hashed lattice sliding with the day's wind).
  First cut: three overlapping puffs a cloud read as a dark smudge (the overlap doubled
  the shade); now puffs lie end to end at half a pool's alpha, and a puff that cannot
  reach the pane is not painted. Trunks turned bright red at golden hour (bark took 90% of
  the hour); bark now takes the foliage share.
- 2026-12-23 agent: UI evidence under Xephyr (debug build, example vault, 150%, wind on):
  day, golden hour, dusk and night on the dark theme, day and dusk on the light one, the
  Legend open, a selected plant (accent glow, dimmed heads unlit), Arrange (the grid still
  shows through the beds' tops). Night reads best: the fresh heads glow like small lanterns.
  Clouds are a soft tenth darker on the dark theme, fainter on the light one; stretched
  levels show the end-to-end puffs with only a slight seam and 8-bit steps in the soft edge.
- 2026-12-23 agent: measured (PERFORMANCE.md Run 33). Probe at noon, 5,000 notes, medians
  of 5: idle frame 1.592 -> 1.509 ms, windy 1.595 -> 1.513 ms, zoomed out 2.252 -> 2.092 ms,
  zoomed-out windy -7 to -11% (alternating rounds), memory unchanged. The real app under
  Xephyr (llvmpipe, so the blur is CPU work), Garden in front with the wind on: 12.48 ->
  11.89 s of CPU per 6 s (-4.7%). `perf.sh` not rerun: no timer, thread, cache or first-frame
  change. `scripts/screenshots.sh garden` refreshed the three Garden shots (wind off there,
  so they show the flat marks and the bloom, not clouds). `graphify update .` (code graph
  current); the doc pass was not run for the reason M66-001 gives (no doc stamps in the
  manifest: a full semantic rebuild of every document).
- 2026-12-23 agent: `./scripts/check.sh` passes (990 tests). Its first run failed one size
  budget, 69.5 MB stripped against 58.5: `target/release/app-ui` was my LTO-off build for the
  CPU comparison. Rebuilt with the shipped profile (fat LTO): 57.45 MB, as the Budgets table's
  57.4 MB.

## Result

Done. The Garden is drawn in flat fills: a head is its silhouette and centre (pale for a
rose and a lily, a dark disc for a sunflower), leaves share the stem's green, crowns and
pines are one opaque colour on a bark trunk, and every shadow is one layer that darkens what
it falls on at every hour on any theme (it was a pale pool on a dark theme). Batched shapes
merge instead of cutting holes (non-zero fill, one winding). The soft part is light only: a
GPU-blurred bloom behind fresh, undimmed heads, strongest at night, and cloud shadows that
drift with the day's wind, none in dead air or at night. Seven new tests (shadow darkening,
bloom and cloud curves, glow selection, one winding, the cloud field's determinism, drift,
wrap and culling) and five rewritten (path bound, centres, the hour's smoothness);
DESIGN.md (Tokens, Garden, daylight, wind,
Motion), AGENTS.md (the Garden's light is the one blur), PERFORMANCE.md Run 33. A Garden
frame is 5-7% cheaper and the real app 4.7% lighter with the wind on; memory unchanged.
No follow-ups.
