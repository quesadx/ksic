//! The Garden's sky: volumetric clouds, their shadows, haze, light shafts and bloom.
//!
//! GPUI draws paths and textured quads and has no shader hook, so the sky is *baked*: a
//! raymarch through a 3D density volume fills two small tiles (a ground layer and a cloud
//! layer) off the UI thread, and the GPU composites them every frame as textured quads. The
//! tiles repeat without a seam and drift on a pure function of the clock, so a frame costs a
//! few quads and the march runs again only when the hour's light has moved (once a minute).
//!
//! - **Volume**: a periodic 4-octave value-noise volume (built once), shaped into a slab of
//!   clouds with a flat base and a rounded top; the day's hash sets how much sky they cover.
//! - **Clouds**: each cloud texel is a view ray down through the slab (Beer-Lambert), lit by a
//!   short march toward the sun, so a cloud is bright on its sunward side and dark underneath.
//! - **Shadows**: each ground texel marches up the sun's ray through the slab, so a shadow
//!   falls the way the plants' own shadows do (`Daylight::sky`) and softens with the penumbra.
//! - **Haze and shafts**: a low mist in the hour's tone; beams hang from cloud edges along the
//!   sun's ray where a gap lets the light through, strongest when the sun is low.
//! - **Bloom**: a blur of the cloud rims, so sunlit edges glow past their outline.
//!
//! Both layers are straight-alpha (the sprite shader blends straight alpha; there is no
//! additive blend), so light is a pale colour over the world and shade a dark one.

use super::daylight::Daylight;
use super::wind::day_seed;
use super::*;
use gpui_kit::{Corners, RenderImage, Rgba};
use std::sync::{Arc, OnceLock};

/// Texels in one tile.
pub(super) const TW: usize = 256;
pub(super) const TH: usize = 128;
/// The world one tile covers, in rems: the sky repeats every 96 by 48 rems.
const TILE: (f32, f32) = (96., 48.);
/// The density volume's resolution: voxels across, down and up.
const VX: usize = 128;
const VY: usize = 64;
const VZ: usize = 16;
/// The slab: the clouds' base altitude and depth, in rems.
const BASE: f32 = 7.;
const DEPTH: f32 = 9.;
/// Optical depth of one rem of full density.
const SIGMA: f32 = 0.55;
const VIEW_STEPS: usize = 10;
const SUN_STEPS: usize = 4;
const SHADOW_STEPS: usize = 10;
const BEAM_STEPS: usize = 20;
/// The most a cloud covers what is under it: plants stay readable through the thickest.
const BODY_ALPHA: f32 = 0.46;
/// Tile widths the sky drifts in a day (across, down). Whole numbers, so the drift is
/// continuous across midnight like the wind.
const DRIFT: (f64, f64) = (240., 60.);

/// Everything the bake reads: the hour's light as colours, the day's character.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Look {
    /// Where a shadow lands per rem of altitude.
    lean: (f32, f32),
    sun: f32,
    /// How much of the sky is cloud and how thick the mist is, 0..1: the day's own.
    cover: f32,
    haze: f32,
    /// A cloud's sunlit side, its underside, the mist and the shadow.
    lit: [f32; 3],
    under: [f32; 3],
    fog: [f32; 3],
    shade: [f32; 3],
    /// The darkest a shadow gets.
    shadow: f32,
}

fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

impl Look {
    /// The sky for `day`'s light over `ground` on `date`. A bright ground (a light theme)
    /// takes darker clouds, stronger shadows and less mist: white cloud on white shows
    /// nothing, and mist would only wash the plants out.
    pub(super) fn new(day: Daylight, ground: Hsla, date: jiff::civil::Date) -> Self {
        let light = day.sky();
        let seed = day_seed(date);
        let bright = {
            let g = Rgba::from(ground);
            (0.30 * g.r + 0.59 * g.g + 0.11 * g.b).clamp(0., 1.)
        };
        // Clouds catch the hour's colour harder than plants do.
        let s = (light.strength * 1.35).clamp(0., 1.);
        let lum = 0.3 + 0.7 * light.sun;
        let glow = light.glow.min(1.15);
        let shade = Rgba::from(day.shadow(ground));
        // Dusk tones: the shade pulled toward the mid tone, so the underside is rose and not blood.
        let dusk = mix3(light.tones[0], light.tones[1], 0.4);
        Self {
            lean: light.lean,
            sun: light.sun,
            cover: 0.1 + 0.5 * jitter(seed, 40),
            haze: (0.35 + 0.65 * jitter(seed, 41).powi(2)) * (1. - 0.8 * bright),
            lit: mix3([1.; 3], mix3(light.tones[1], light.tones[2], 0.55), s)
                .map(|c| (c * glow * lum * (1. - 0.2 * bright)).min(1.)),
            under: mix3([0.70, 0.78, 0.92], dusk, s * 0.85)
                .map(|c| (c * lum * 1.1 * (1. - 0.4 * bright)).min(1.)),
            fog: mix3([0.80, 0.86, 0.96], light.tones[1], s * 0.7).map(|c| c * lum),
            shade: [shade.r, shade.g, shade.b],
            shadow: (shade.a * 2.0).min(0.24) * (1. + 0.6 * bright) * (0.4 + 0.6 * light.sun),
        }
    }
}

fn scramble(mut h: u32) -> u32 {
    h ^= h >> 16;
    h = h.wrapping_mul(0x7FEB_352D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846C_A68B);
    h ^ (h >> 16)
}

/// A hash of three lattice coordinates to 0..1. The coordinates are chained, not xored
/// together: an xor of products leaves whole rows and columns with the same value, which
/// shows as hard-edged rectangles in the tail of the noise.
fn lattice(x: u32, y: u32, z: u32, octave: u32) -> f32 {
    let mut h = scramble(x.wrapping_add(octave.wrapping_mul(0x9E37_79B1)));
    h = scramble(h ^ y.wrapping_mul(0x85EB_CA6B));
    h = scramble(h ^ z.wrapping_mul(0xC2B2_AE35));
    (h >> 8) as f32 / 16_777_216.
}

fn smooth(t: f32) -> f32 {
    t * t * (3. - 2. * t)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Value noise 0..1 over a unit tile, periodic in `u` and `v` with `cells` cells across and
/// down, so the tile repeats; `w` is in cell units and does not wrap.
fn noise(u: f32, v: f32, w: f32, cells: (u32, u32), octave: u32) -> f32 {
    let (x, y) = (u * cells.0 as f32, v * cells.1 as f32);
    let (fx, fy, fz) = (x.floor(), y.floor(), w.floor());
    let (tx, ty, tz) = (smooth(x - fx), smooth(y - fy), smooth(w - fz));
    let (x0, y0, z0) = (fx as u32 % cells.0, fy as u32 % cells.1, fz as u32);
    let (x1, y1) = ((x0 + 1) % cells.0, (y0 + 1) % cells.1);
    let at = |x, y, z| lattice(x, y, z, octave);
    let plane = |z| {
        lerp(
            lerp(at(x0, y0, z), at(x1, y0, z), tx),
            lerp(at(x0, y1, z), at(x1, y1, z), tx),
            ty,
        )
    };
    lerp(plane(z0), plane(z0 + 1), tz)
}

/// Four octaves, 0..1, the biggest cloud 24 rems across and the finest detail 3.
fn fbm(u: f32, v: f32, w: f32) -> f32 {
    let (mut sum, mut total, mut weight) = (0., 0., 0.5);
    for octave in 0..4u32 {
        let cells = (6 << octave, 3 << octave);
        sum += weight * noise(u, v, w * (2u32 << octave) as f32, cells, octave);
        total += weight;
        weight *= 0.65;
    }
    sum / total
}

/// The density volume, built once for the whole app and shared by every window.
fn volume() -> &'static [u8] {
    static VOLUME: OnceLock<Vec<u8>> = OnceLock::new();
    VOLUME.get_or_init(|| {
        let mut data = Vec::with_capacity(VX * VY * VZ);
        for k in 0..VZ {
            let w = k as f32 / (VZ - 1) as f32;
            for j in 0..VY {
                for i in 0..VX {
                    let f = fbm(i as f32 / VX as f32, j as f32 / VY as f32, w);
                    data.push((f * 255.).round() as u8);
                }
            }
        }
        data
    })
}

/// The volume at a point of the unit tile (wrapping) and a height `w` of 0..1, trilinear.
fn sample(vol: &[u8], u: f32, v: f32, w: f32) -> f32 {
    let x = u.rem_euclid(1.) * VX as f32;
    let y = v.rem_euclid(1.) * VY as f32;
    let z = w.clamp(0., 1.) * (VZ - 1) as f32;
    let (fx, fy, fz) = (x.floor(), y.floor(), z.floor());
    let (tx, ty, tz) = (x - fx, y - fy, z - fz);
    let (x0, y0, z0) = (
        fx as usize % VX,
        fy as usize % VY,
        (fz as usize).min(VZ - 1),
    );
    let (x1, y1, z1) = ((x0 + 1) % VX, (y0 + 1) % VY, (z0 + 1).min(VZ - 1));
    let at = |x: usize, y: usize, z: usize| f32::from(vol[(z * VY + y) * VX + x]);
    let plane = |z| {
        lerp(
            lerp(at(x0, y0, z), at(x1, y0, z), tx),
            lerp(at(x0, y1, z), at(x1, y1, z), tx),
            ty,
        )
    };
    lerp(plane(z0), plane(z1), tz) / 255.
}

/// Cloud density 0..1: the noise cut at `threshold` and weighted by the slab's profile, a flat
/// base under a rounded top.
fn density(vol: &[u8], threshold: f32, u: f32, v: f32, w: f32) -> f32 {
    let bottom = smooth((w / 0.3).clamp(0., 1.));
    let top = 1. - smooth(((w - 0.5) / 0.5).clamp(0., 1.));
    let profile = bottom * top;
    let f = sample(vol, u, v, w) * (0.7 + 0.3 * profile);
    (((f - threshold) * 7.).clamp(0., 1.) * profile.sqrt()).clamp(0., 1.)
}

/// A tile texel at a fractional position (texel centres at whole numbers), wrapping, bilinear.
fn tap(buf: &[f32], x: f32, y: f32) -> f32 {
    let (fx, fy) = (x.floor(), y.floor());
    let (tx, ty) = (x - fx, y - fy);
    let at = |x: f32, y: f32| {
        buf[(y as isize).rem_euclid(TH as isize) as usize * TW
            + (x as isize).rem_euclid(TW as isize) as usize]
    };
    lerp(
        lerp(at(fx, fy), at(fx + 1., fy), tx),
        lerp(at(fx, fy + 1.), at(fx + 1., fy + 1.), tx),
        ty,
    )
}

/// A wrapped box blur of radius `r` texels, along x then y.
fn blur(buf: &mut [f32], r: usize) {
    let mut line = vec![0f32; TW.max(TH)];
    let mut pass = |buf: &mut [f32], len: usize, stride: usize, lines: usize, step: usize| {
        let span = (2 * r + 1) as f32;
        for l in 0..lines {
            let base = l * step;
            let get = |i: isize| buf[base + (i.rem_euclid(len as isize) as usize) * stride];
            let mut sum: f32 = (-(r as isize)..=r as isize).map(get).sum();
            for (i, out) in line.iter_mut().enumerate().take(len) {
                // A running sum drifts a hair below zero, and a root or power of that is NaN.
                *out = (sum / span).max(0.);
                sum += get((i + r + 1) as isize) - get(i as isize - r as isize);
            }
            for (i, value) in line.iter().enumerate().take(len) {
                buf[base + i * stride] = *value;
            }
        }
    };
    pass(buf, TW, 1, TH, TW);
    pass(buf, TH, TW, TW, 1);
}

/// A shadow's strength from its optical depth: a thin cloud throws a faint one, a thick core a full one.
fn thin_out(depth: f32) -> f32 {
    smooth(((depth - 0.15) / 0.85).clamp(0., 1.))
}

/// Straight-alpha `src` over straight-alpha `dst`.
fn over(dst: [f32; 4], src: [f32; 4]) -> [f32; 4] {
    let keep = dst[3] * (1. - src[3]);
    let a = src[3] + keep;
    if a < 1e-5 {
        return [src[0], src[1], src[2], 0.];
    }
    let c = |i: usize| (src[i] * src[3] + dst[i] * keep) / a;
    [c(0), c(1), c(2), a]
}

/// The baked sky, as one GPUI image: the ground's mist, shadows and light shafts with the clouds
/// and their bloom composited over them. Both lie at the same place and drift together, so one
/// image paints what two would, with half the fill and memory.
pub(super) struct Tiles {
    image: Arc<RenderImage>,
}

/// BGRA bytes, as GPUI paints them, into an image.
fn image_of(bgra: Vec<u8>) -> Option<Arc<RenderImage>> {
    let buffer = image::RgbaImage::from_raw((TW + 2) as u32, (TH + 2) as u32, bgra)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(buffer)])))
}

/// One 8-bit BGRA pixel from a straight-alpha colour.
fn pack(px: [f32; 4]) -> [u8; 4] {
    let byte = |c: f32| (c * 255.).round().clamp(0., 255.) as u8;
    [byte(px[2]), byte(px[1]), byte(px[0]), byte(px[3])]
}

/// Raymarch the sky for `look` into its two tiles.
pub(super) fn bake(look: &Look) -> Option<Tiles> {
    let vol = volume();
    // Cover moves the cut: more cover, a lower threshold, more of the noise is cloud.
    let threshold = 0.68 - 0.17 * look.cover;
    let dens = |x: f32, y: f32, w: f32| density(vol, threshold, x / TILE.0, y / TILE.1, w);
    let n = TW * TH;
    let rem_x = |i: usize| (i as f32 + 0.5) * TILE.0 / TW as f32;
    let rem_y = |j: usize| (j as f32 + 0.5) * TILE.1 / TH as f32;
    let (lx, ly) = look.lean;
    // Clouds shade themselves along a slanted ray even at noon (a puff is brighter on the side
    // the light comes from); the ground shadows keep the plants' own lean.
    let (sx, sy) = (lx + 0.7, ly + 0.45);

    // The clouds: a view ray down through the slab per texel, lit by a march to the sun.
    let dz = DEPTH / VIEW_STEPS as f32;
    let mut opacity = vec![0f32; n];
    let mut light = vec![0f32; n];
    let mut rim = vec![0f32; n];
    // The cloud's thickness in rems, a height field the relief shading reads below.
    let mut thick = vec![0f32; n];
    for j in 0..TH {
        for i in 0..TW {
            let (x, y) = (rem_x(i), rem_y(j));
            let (mut t, mut c, mut e) = (1f32, 0f32, 0f32);
            for s in 0..VIEW_STEPS {
                let w = 1. - (s as f32 + 0.5) / VIEW_STEPS as f32;
                let z = BASE + w * DEPTH;
                // A cloud at altitude z is drawn z rems above the ground point it stands over.
                let d = dens(x, y + z, w);
                if d < 0.01 {
                    continue;
                }
                thick[j * TW + i] += d * dz;
                let a = 1. - (-d * SIGMA * dz).exp();
                let h = DEPTH * 0.8 / SUN_STEPS as f32;
                let mut depth = 0.;
                for k in 1..=SUN_STEPS {
                    let up = h * k as f32;
                    depth += dens(x - sx * up, y + z - sy * up, w + up / DEPTH);
                }
                let toward = (-depth * SIGMA * 2.2 * h).exp();
                // Sky light from above plus the sun through the cloud.
                c += t * a * (0.22 * (0.4 + 0.6 * w) + 0.95 * toward);
                e += t * a * toward * (1. - d).powi(2);
                t *= 1. - a;
                if t < 0.03 {
                    break;
                }
            }
            let at = j * TW + i;
            opacity[at] = 1. - t;
            if t < 0.999 {
                light[at] = c / (1. - t);
                rim[at] = e;
            }
        }
    }

    // Relief: light a puff as a bump of its thickness, so the side toward the sun glows and the
    // far side sinks, the way a cumulus reads even from straight above.
    blur(&mut thick, 1);
    let to_sun = {
        let (x, y, z) = (-(lx + 0.45), -(ly + 0.3), 0.8f32);
        let len = (x * x + y * y + z * z).sqrt();
        (x / len, y / len, z / len)
    };
    for j in 0..TH {
        for i in 0..TW {
            let at = |i: usize, j: usize| thick[(j % TH) * TW + i % TW];
            let gx = (at(i + 1, j) - at(i + TW - 1, j)) * 0.5;
            let gy = (at(i, j + 1) - at(i, j + TH - 1)) * 0.5;
            // Slope per texel is rems per 0.375 rem; 0.8 keeps a thick puff's flank steep, not vertical.
            let (nx, ny, nz) = (-gx * 0.8, -gy * 0.8, 1.);
            let len = (nx * nx + ny * ny + nz * nz).sqrt();
            let lambert = (nx * to_sun.0 + ny * to_sun.1 + nz * to_sun.2) / len;
            let here = j * TW + i;
            // Half the sun's march, half the relief; a flat top (lambert 0.8) keeps its brightness.
            light[here] = 0.40 * light[here] + 0.80 * ((lambert - 0.25) / 0.75).clamp(0., 1.);
        }
    }

    // The ground: what the clouds' shadows cover, found by marching up the sun's ray.
    let mut shadow = vec![0f32; n];
    for j in 0..TH {
        for i in 0..TW {
            let (x, y) = (rem_x(i), rem_y(j));
            let mut depth = 0.;
            for s in 0..SHADOW_STEPS {
                let w = (s as f32 + 0.5) / SHADOW_STEPS as f32;
                let z = BASE + w * DEPTH;
                depth += dens(x - lx * z, y - ly * z, w);
            }
            shadow[j * TW + i] = 1. - (-depth * SIGMA * dz).exp();
        }
    }
    // The sun is not a point: its penumbra softens every edge.
    blur(&mut shadow, 2);
    blur(&mut shadow, 2);

    // Beams hang from a cloud's edge down the sun's ray (on screen, mostly straight down and
    // leaning with the sun); the share of the beam's column that is cloud decides if it shows.
    let norm = (lx * lx + (1. + ly) * (1. + ly)).sqrt();
    let dir = (lx / norm, (1. + ly) / norm);
    let low = ((lx * lx + ly * ly).sqrt() * 2.).clamp(0., 1.);
    let beam_strength = 0.30 * look.sun * (0.35 + 0.65 * low);
    let mut beam = vec![0f32; n];
    for j in 0..TH {
        for i in 0..TW {
            let mut m = 0.;
            for k in 1..=BEAM_STEPS {
                let back = k as f32 * 2.2;
                m += tap(&opacity, i as f32 - dir.0 * back, j as f32 - dir.1 * back);
            }
            m /= BEAM_STEPS as f32;
            // Nothing where the column is clear, most where it is a third cloud, and the
            // shadow below takes over where it is full.
            beam[j * TW + i] =
                smooth((m * 3.).min(1.)) * (1. - m) * (1. - thin_out(shadow[j * TW + i]));
        }
    }
    blur(&mut beam, 2);
    blur(&mut beam, 2);

    // Bloom: the rims, spread wide and narrow.
    let mut near = rim.clone();
    blur(&mut near, 2);
    blur(&mut near, 2);
    let mut wide = rim;
    for _ in 0..3 {
        blur(&mut wide, 6);
    }

    let halo = mix3(look.lit, [1.; 3], 0.4);
    // Each image carries one texel of the tile's far side all round, so the GPU's bilinear
    // filter at a tile's edge reads its real neighbour and the tiles meet without a seam.
    let mut pixels = Vec::with_capacity((TW + 2) * (TH + 2) * 4);
    for bj in 0..TH + 2 {
        for bi in 0..TW + 2 {
            let (i, j) = ((bi + TW - 1) % TW, (bj + TH - 1) % TH);
            let at = j * TW + i;
            let (x, y) = (rem_x(i), rem_y(j));
            // The mist: the slab's lowest slice, slid aside so it does not trace the clouds.
            let mist = smooth(
                ((sample(vol, x / TILE.0 + 0.37, y / TILE.1 + 0.21, 0.) - 0.38) / 0.34)
                    .clamp(0., 1.),
            );
            let fog = look.haze * 0.30 * mist * (0.6 + 0.4 * (1. - look.sun));
            let mut px = [look.fog[0], look.fog[1], look.fog[2], fog];
            px = over(
                px,
                [
                    look.shade[0],
                    look.shade[1],
                    look.shade[2],
                    thin_out(shadow[at]) * look.shadow,
                ],
            );
            px = over(
                px,
                [
                    look.lit[0],
                    look.lit[1],
                    look.lit[2],
                    (beam[at] * beam_strength).min(0.35),
                ],
            );

            let glow = ((0.6 * near[at] + 0.4 * wide[at]) * 2.2).min(0.25) * (0.3 + 0.7 * look.sun);
            let t = light[at].clamp(0., 1.);
            let cloud = mix3(look.under, look.lit, t);
            let body = over(
                [halo[0], halo[1], halo[2], glow],
                [cloud[0], cloud[1], cloud[2], opacity[at] * BODY_ALPHA],
            );
            pixels.extend(pack(over(px, body)));
        }
    }
    Some(Tiles {
        image: image_of(pixels)?,
    })
}

/// What a frame needs to paint the sky: the baked tiles and where the drift has them.
#[derive(Clone)]
pub(super) struct Sky {
    pub(super) tiles: Arc<Tiles>,
    /// How far across and down the sky has drifted, in tile fractions 0..1.
    pub(super) drift: (f32, f32),
}

/// How far the sky has drifted `secs` after local midnight. Linear in the clock, with whole
/// tile widths a day, so it is the same in every window and never steps at midnight.
pub(super) fn drift_at(secs: f64) -> (f32, f32) {
    let day = secs / 86_400.;
    (
        (day * DRIFT.0).fract() as f32,
        (day * DRIFT.1).fract() as f32,
    )
}

/// Seconds after local midnight at `now`.
pub(super) fn secs_of(now: &jiff::ZonedDateTime) -> f64 {
    f64::from(now.hour()) * 3600.
        + f64::from(now.minute()) * 60.
        + f64::from(now.second())
        + f64::from(now.subsec_nanosecond()) * 1e-9
}

impl Sky {
    /// Paint both layers over `view` (the pane in world pixels), `origin` placing the world.
    /// Tiles sit on whole pixels and are whole pixels wide, so neighbours meet exactly and
    /// the drift moves a pixel at a time, too slowly for the eye to see the step.
    pub(super) fn paint(&self, origin: Point<Pixels>, view: Rect, rem: f32, window: &mut Window) {
        let tw = (TILE.0 * rem).round().max(1.);
        let th = (TILE.1 * rem).round().max(1.);
        let (shift_x, shift_y) = ((self.drift.0 * tw).round(), (self.drift.1 * th).round());
        let (ox, oy) = (f32::from(origin.x).round(), f32::from(origin.y).round());
        let first = ((view[0] - shift_x) / tw).floor() as i32;
        let last = ((view[2] - shift_x) / tw).floor() as i32;
        let top = ((view[1] - shift_y) / th).floor() as i32;
        let bottom = ((view[3] - shift_y) / th).floor() as i32;
        let image = &self.tiles.image;
        for row in top..=bottom {
            for column in first..=last {
                let x = ox + shift_x + column as f32 * tw;
                let y = oy + shift_y + row as f32 * th;
                let bounds = Bounds::new(point(px(x), px(y)), gpui_kit::size(px(tw), px(th)));
                // The image is the tile plus a texel's border all round; only the tile shows.
                let (bx, by) = (tw / TW as f32, th / TH as f32);
                let image_bounds = Bounds::new(
                    point(px(x - bx), px(y - by)),
                    gpui_kit::size(px(tw + 2. * bx), px(th + 2. * by)),
                );
                let _ = window.paint_image(
                    bounds,
                    image_bounds,
                    Corners::default(),
                    Arc::clone(image),
                    0,
                    false,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noon() -> Look {
        Look::new(
            super::super::daylight::Daylight::at(12 * 60, 100),
            gpui_kit::hsla(0.6, 0.1, 0.1, 1.),
            jiff::civil::date(2026, 12, 20),
        )
    }

    /// The tile's pixels, BGRA, to inspect.
    fn bytes(image: &RenderImage) -> &[u8] {
        image.as_bytes(0).expect("one frame")
    }

    #[test]
    fn the_noise_repeats_without_a_seam() {
        for w in [0., 0.3, 0.9] {
            for v in [0., 0.37, 0.8] {
                let edge = fbm(0., v, w);
                let wrapped = fbm(1. - 1e-5, v, w);
                assert!((edge - wrapped).abs() < 1e-3, "{edge} vs {wrapped}");
                let edge = fbm(v, 0., w);
                let wrapped = fbm(v, 1. - 1e-5, w);
                assert!((edge - wrapped).abs() < 1e-3, "{edge} vs {wrapped}");
            }
        }
    }

    #[test]
    fn the_drift_never_steps_at_midnight() {
        let (a, b) = (drift_at(0.), drift_at(86_399.999));
        assert!(a.0 == 0. && a.1 == 0.);
        // Just before midnight the fraction is just under a whole tile: the same place.
        assert!(b.0 > 0.99 && b.1 > 0.99, "{b:?}");
        let (early, later) = (drift_at(3600.), drift_at(3601.));
        assert!(
            later.0 > early.0 || later.0 < early.0 - 0.9,
            "it moves along"
        );
    }

    #[test]
    fn a_bake_is_deterministic_and_has_cloud_and_shadow() {
        let look = noon();
        let (one, two) = (bake(&look).expect("tiles"), bake(&look).expect("tiles"));
        assert_eq!(bytes(&one.image), bytes(&two.image));
        let alphas = bytes(&one.image)
            .chunks(4)
            .map(|px| px[3])
            .collect::<Vec<_>>();
        assert!(alphas.iter().any(|&a| a > 40), "some cloud or shadow");
        assert!(alphas.iter().any(|&a| a < 5), "some clear sky");
        // A cloud, its bloom and a shadow together never hide more than 75% of a plant.
        assert!(
            f32::from(*alphas.iter().max().unwrap_or(&0)) <= 0.75 * 255. + 1.,
            "the plants stay readable"
        );
        // The border is the far side of the tile, so the filter finds no seam.
        let at = |i: usize, j: usize| &bytes(&one.image)[((j * (TW + 2)) + i) * 4..][..4];
        assert_eq!(at(0, 5), at(TW, 5), "left border is the right edge");
        assert_eq!(at(TW + 1, 5), at(1, 5), "right border is the left edge");
        assert_eq!(at(7, 0), at(7, TH), "top border is the bottom edge");
    }

    #[test]
    fn night_is_dimmer_than_noon() {
        let night = Look::new(
            super::super::daylight::Daylight::at(0, 100),
            gpui_kit::hsla(0.6, 0.1, 0.1, 1.),
            jiff::civil::date(2026, 12, 20),
        );
        let bright = |look: &Look| look.lit.iter().sum::<f32>();
        assert!(bright(&night) < bright(&noon()) * 0.6);
        assert!(night.shadow < noon().shadow, "moon shadows are faint");
    }
}
