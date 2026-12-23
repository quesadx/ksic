//! The marks the Garden paints: trees, soil, shadows and plants, each batched into a few
//! paths so the paint-call count is a property of the code, not of the vault.
//!
//! Every mark is a flat fill, as the rest of the app is: no lit copies, no stacked rings.
//! The one soft thing is light, which GPUI draws as a blurred shape in a single instanced
//! pass: the bloom behind a fresh flower's head here, the clouds' shadows in
//! [`clouds`](super::wind::Wind::clouds).
//!
//! The world and the Legend's pictures both stamp these pieces, so a picture in the key
//! is the mark itself, never a drawing of it that could drift.

use super::flowers::{self, HeadPaths, centre_tone, paint_head};
use super::wind;
use super::*;
use gpui_kit::{BoxShadow, Corners};

/// A slightly lumpy ellipse of `n` corners, at most 10: a canopy is not compass-drawn.
/// An array and `polygon`, not a Vec and `add_polygon`: daylight paints a pool under every
/// plant every frame, and a plant's pool is a few pixels across, so it gets fewer corners
/// than a canopy.
#[allow(clippy::too_many_arguments)]
pub(super) fn blob(
    path: &mut PathBuilder,
    p: &impl Fn(f32, f32) -> Point<Pixels>,
    x: f32,
    y: f32,
    rx: f32,
    ry: f32,
    seed: u64,
    n: usize,
) {
    let mut ring = [point(px(0.), px(0.)); 10];
    for (k, corner) in ring.iter_mut().enumerate().take(n) {
        let angle = k as f32 * std::f32::consts::TAU / n as f32;
        let lump = 0.9 + jitter(seed, 40 + k as u32) * 0.2;
        *corner = p(x + rx * lump * angle.cos(), y + ry * lump * angle.sin());
    }
    polygon(path, &ring[..n]);
}

/// Shadows on the ground: the beds' strips and the plants' pools share one flat path, in
/// the hour's shadow colour.
pub(super) struct Shadows {
    pools: PathBuilder,
}

impl Shadows {
    pub(super) fn new() -> Self {
        Self {
            pools: solid_fill(),
        }
    }

    /// A taller plant throws a longer shadow, as a small pool at its foot.
    pub(super) fn plant(
        &mut self,
        stand: &Stand,
        rem: f32,
        day: &Daylight,
        p: &impl Fn(f32, f32) -> Point<Pixels>,
    ) {
        if !day.is_on() {
            return;
        }
        let (sx, sy) = day.shadow_offset((stand.base - stand.top) * 0.8);
        let (x, foot) = (stand.x + sx, stand.base + sy);
        blob(
            &mut self.pools,
            p,
            x,
            foot,
            rem * 0.36,
            rem * 0.14,
            stand.seed,
            8,
        );
    }

    pub(super) fn paint(self, colors: PlantColors, window: &mut Window) {
        if !colors.day.is_on() {
            return;
        }
        if let Ok(path) = self.pools.build() {
            window.paint_path(path, colors.shadow());
        }
    }
}

/// The wood between the beds: shadows, trunks, canopies and pines, one flat fill each.
pub(super) struct Wood {
    shadows: PathBuilder,
    trunks: PathBuilder,
    canopies: PathBuilder,
    pines: PathBuilder,
}

/// How much of the green a canopy and a pine take over the ground: quieter than a plant.
/// Mixed in, not painted translucent, so a trunk never shows through its crown.
const CANOPY: f32 = 0.45;
const PINE: f32 = 0.58;

impl Wood {
    pub(super) fn new() -> Self {
        Self {
            shadows: solid_fill(),
            trunks: solid_fill(),
            canopies: solid_fill(),
            pines: solid_fill(),
        }
    }

    /// One tree. The index, not the visible count, seeds the lumps: a tree keeps its shape.
    /// `lean` is the wind's push on it, a signed share of a full bend (+1 to the right): a
    /// canopy moves a fifth of its radius at most, and the higher a pine's tier the more.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn add(
        &mut self,
        tree: &Tree,
        seed: u64,
        rem: f32,
        day: &Daylight,
        lean: f32,
        p: &impl Fn(f32, f32) -> Point<Pixels>,
    ) {
        let (x, y, r) = (tree.x, tree.y, tree.r);
        let (sx, sy) = day.shadow_offset(r * 2.);
        blob(
            &mut self.shadows,
            p,
            x + r * 0.2 + sx,
            y + sy,
            r,
            r * 0.36,
            seed,
            10,
        );
        let trunk = rem * 0.07;
        // The trunk bends a little under its canopy, so the two stay joined.
        let head = lean * r * 0.08;
        polygon(
            &mut self.trunks,
            &[
                p(x - trunk, y),
                p(x + trunk, y),
                p(x + trunk * 0.7 + head, y - r),
                p(x - trunk * 0.7 + head, y - r),
            ],
        );
        if !tree.pine {
            let swing = lean * r * 0.2;
            blob(
                &mut self.canopies,
                p,
                x + swing,
                y - r * 1.7,
                r,
                r * 0.9,
                seed,
                10,
            );
            return;
        }
        // A toy pine: three chubby tiers in one outline (so the tiers never double
        // the fill) whose skirts sag a little. Each tier is `(height of its base, half
        // width)`.
        const TIERS: [(f32, f32); 3] = [(1.85, 0.55), (1.15, 0.85), (0.45, 1.1)];
        let sag = r * 0.12;
        // A point `dx` off the axis at `up` radii high and `down` lower, moved by the wind
        // as far as its height: the tip sways most, the skirt hardly.
        let at = |dx: f32, up: f32, down: f32| {
            let reach = up / 2.6;
            p(x + dx + lean * r * 0.28 * reach * reach, y - r * up + down)
        };
        let pines = &mut self.pines;
        pines.move_to(at(0., 2.6, 0.));
        for (k, (up, half)) in TIERS.iter().enumerate() {
            pines.line_to(at(r * half, *up, 0.));
            if k < 2 {
                // In to the next tier's shoulder, along the skirt's sag.
                pines.curve_to(at(r * half * 0.5, *up, 0.), at(r * half * 0.75, *up, sag));
            }
        }
        // A belly under the last tier, then up the left side the same way.
        let (foot, spread) = (TIERS[2].0, r * TIERS[2].1);
        pines.curve_to(at(-spread, foot, 0.), at(0., foot, sag * 2.));
        for (up, half) in TIERS.iter().take(2).rev() {
            pines.line_to(at(-r * half * 0.5, *up, 0.));
            pines.curve_to(at(-r * half, *up, 0.), at(-r * half * 0.75, *up, sag));
        }
        pines.close();
    }

    pub(super) fn paint(self, colors: PlantColors, window: &mut Window) {
        let shadow = if colors.day.is_on() {
            colors.shadow()
        } else {
            colors.border.opacity(0.35)
        };
        for (path, color) in [
            (self.shadows, shadow),
            (self.trunks, colors.bark),
            (self.canopies, colors.over_ground(colors.green, CANOPY)),
            (self.pines, colors.over_ground(colors.green, PINE)),
        ] {
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        }
    }
}

/// The soil: three flat steps of the border token for each slab, no tile edges (the
/// outline alone reads cleaner at 1,000 notes), and the grass that grows on them.
pub(super) struct Soil {
    tops: PathBuilder,
    left_faces: PathBuilder,
    right_faces: PathBuilder,
    outlines: PathBuilder,
    /// What grows on the soil, batched across every plot: it thickens with the bed.
    tufts: PathBuilder,
}

impl Soil {
    pub(super) fn new() -> Self {
        Self {
            tops: PathBuilder::fill(),
            left_faces: PathBuilder::fill(),
            right_faces: PathBuilder::fill(),
            outlines: PathBuilder::stroke(px(scale::HAIRLINE_PX)),
            tufts: PathBuilder::stroke(px(scale::HAIRLINE_PX)),
        }
    }

    /// One bed: its slab with the pushed corners and skirt, its outline, a strip of
    /// shadow along the two front edges and a tuft of grass for each note, leaning with
    /// the wind (`lean`, a signed share of a full bend).
    pub(super) fn add(
        &mut self,
        plot: &Plot,
        rem: f32,
        day: &Daylight,
        shadows: &mut Shadows,
        lean: f32,
        p: &impl Fn(f32, f32) -> Point<Pixels>,
    ) {
        let (dx, dy) = (rem * scale::ISO_DX, rem * scale::ISO_DY);
        let skirt = rem * scale::X2;
        let corners = plot.corners(dx, dy);
        let [top, right, bottom, left] = corners;
        polygon(&mut self.tops, &corners.map(|(x, y)| p(x, y)));
        polygon(
            &mut self.left_faces,
            &[
                p(left.0, left.1),
                p(bottom.0, bottom.1),
                p(bottom.0, bottom.1 + skirt),
                p(left.0, left.1 + skirt),
            ],
        );
        polygon(
            &mut self.right_faces,
            &[
                p(bottom.0, bottom.1),
                p(right.0, right.1),
                p(right.0, right.1 + skirt),
                p(bottom.0, bottom.1 + skirt),
            ],
        );
        if day.is_on() {
            // A strip along the slab's two front edges, so it never lies under the
            // slab's see-through faces. It leans away from the sun.
            let (sx, sy) = day.shadow_offset(rem * 2.);
            let reach = 1.3;
            let (ox, oy) = (sx * reach, sy * reach + rem * 0.2 * reach);
            polygon(
                &mut shadows.pools,
                &[
                    p(left.0, left.1 + skirt),
                    p(bottom.0, bottom.1 + skirt),
                    p(right.0, right.1 + skirt),
                    p(right.0 + ox, right.1 + skirt + oy),
                    p(bottom.0 + ox, bottom.1 + skirt + oy),
                    p(left.0 + ox, left.1 + skirt + oy),
                ],
            );
        }
        self.outlines.move_to(p(top.0, top.1));
        for corner in [right, bottom, left, top] {
            self.outlines.line_to(p(corner.0, corner.1));
        }

        let (cols, rows) = (plot.cols as f32, plot.rows as f32);
        let lane = |n: u32| jitter(plot.seed, 100 + n);
        // Grass: one tuft per note, so a bed's turf is as full as the folder.
        for i in 0..plot.count as u32 {
            let (x, y) = plot.at(lane(i * 2) * cols, lane(i * 2 + 1) * rows, dx, dy);
            for (side, tall) in [(-0.12, 0.6), (0., 1.), (0.12, 0.7)] {
                self.tufts.move_to(p(x + side * rem, y));
                self.tufts.line_to(p(
                    x + side * rem * 1.5 + lean * rem * 0.18 * tall,
                    y - rem * 0.35 * tall,
                ));
            }
        }
    }

    pub(super) fn paint(self, colors: PlantColors, window: &mut Window) {
        for (path, color) in [
            (self.tops, colors.border.opacity(0.25)),
            (self.right_faces, colors.border.opacity(0.45)),
            (self.left_faces, colors.border.opacity(0.65)),
        ] {
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        }
        if let Ok(path) = self.outlines.build() {
            window.paint_path(path, colors.border);
        }
        if let Ok(path) = self.tufts.build() {
            window.paint_path(path, colors.green.opacity(0.55));
        }
    }
}

/// A plant as the painter needs it: where it stands and what it says.
pub(super) struct Stand {
    /// Where the stem meets the ground.
    pub(super) x: f32,
    pub(super) base: f32,
    /// The stem's tip, where the head sits.
    pub(super) top: f32,
    /// How far the tip stands off the foot, sideways: each plant's own, from its hash.
    pub(super) lean: f32,
    pub(super) seed: u64,
    pub(super) kind: Kind,
    pub(super) in_refs: usize,
    /// The plant's age bucket times two, plus one when something else is pointed at.
    pub(super) bucket: usize,
    /// The pointed-at plant is drawn apart, in the accent.
    pub(super) selected: bool,
    /// The wind's push on it, a signed share of a full bend (+1 to the right).
    pub(super) sway: f32,
}

/// A head that blooms: the centre of its light and the head's radius on screen, the
/// batch whose colour it takes (`None` for the selected plant's accent), and how much
/// of the hour's bloom it gets (less as the note goes stale).
struct Glow {
    at: Point<Pixels>,
    r: f32,
    key: Option<usize>,
    strength: f32,
}

/// Below this share of the bloom a head does not glow at all: a stale note's is too faint
/// to see and would cost a shape for nothing.
const FAINTEST_GLOW: f32 = 0.2;

/// The plants of a frame, batched by quantized age (x dimmed), so the paint-call count
/// is a property of the code, not of the vault size: at most 16 foliage batches (stems
/// and leaves in one green) and 24 heads (three kinds by four steps of age, dimmed or
/// not) of two, plus the selected plant's three. The selected plant is kept apart and
/// painted last, in the accent. The bloom is one blurred shape per glowing head, all in
/// one instanced batch, and only heads that are fresh, undimmed and big enough to show
/// glow.
pub(super) struct Plants {
    foliage: BTreeMap<usize, PathBuilder>,
    heads: BTreeMap<usize, HeadPaths>,
    selected: PathBuilder,
    selected_head: HeadPaths,
    /// The selected plant's kind, which picks its centre.
    selected_kind: Option<Kind>,
    glows: Vec<Glow>,
}

/// A stem's half width at its foot and at its tip, in rem: it scales with the world,
/// and a tree's trunk (0.07) is thicker than any stem.
const STEM: (f32, f32) = (0.055, 0.032);

impl Plants {
    pub(super) fn new() -> Self {
        Self {
            foliage: BTreeMap::new(),
            heads: BTreeMap::new(),
            selected: solid_fill(),
            selected_head: HeadPaths::new(),
            selected_kind: None,
            glows: Vec::new(),
        }
    }

    /// One plant: its stem, a leaf for each note that links to it, and its head.
    pub(super) fn add(&mut self, stand: &Stand, rem: f32, p: &impl Fn(f32, f32) -> Point<Pixels>) {
        let Stand {
            x,
            base,
            top,
            lean,
            seed,
            kind,
            in_refs,
            bucket,
            selected,
            sway,
        } = *stand;
        let foliage = if selected {
            &mut self.selected
        } else {
            self.foliage.entry(bucket).or_insert_with(solid_fill)
        };
        let height = base - top;
        // The wind bends the tip sideways, and the tip sinks as the stem arcs.
        let push = sway * height * wind::BEND;
        let bend = (push, push * push / (2. * height.max(1.)));
        flowers::stem(
            foliage,
            (x, base),
            top,
            lean,
            bend,
            (rem * STEM.0, rem * STEM.1),
            p,
        );

        // shortcut: drawn leaves cap at stem spacing so short stems stay readable,
        // upgrade when leaf count on tiny plants needs to stay exact.
        let leaf_count = in_refs
            .min(12)
            .min(((height / (rem * 0.5)) as usize).max(1));
        // A lily's leaves are long and slim, a sunflower's broad.
        let (long, broad, rise) = kind.leaf();
        for leaf in 0..leaf_count {
            let t = (leaf + 1) as f32 / (leaf_count + 1) as f32;
            // Follow the stem's bent curve so leaves sit on it, not beside it.
            let attach = flowers::stem_point((x, base), top, lean, bend, t);
            // Alternating sides up the stem.
            let side = if leaf % 2 == 0 { 1. } else { -1. };
            // Leaves alternate sides, so one may reach past the next attachment.
            let spacing = height / (leaf_count + 1) as f32;
            let length = (spacing * 1.6).clamp(rem * 0.3, rem * 0.8)
                * (0.85 + jitter(seed, leaf as u32 + 9) * 0.2)
                * long;
            let width = (length * 0.22).clamp(rem * 0.07, rem * 0.14) * broad;
            flowers::leaf(foliage, attach, side, (length, width), rise, p);
        }
        // The head sits on the stem's tip: a bud, which three references open to half
        // as big again. The selected plant's is part of it, in the accent.
        let radius =
            (height * 0.14).clamp(rem * 0.36, rem * 0.46) * if in_refs >= 3 { 1.45 } else { 1. };
        let at = (x + lean + bend.0, top + bend.1 - radius * 0.55);
        let key = head_key(kind, bucket);
        let head = if selected {
            self.selected_kind = Some(kind);
            &mut self.selected_head
        } else {
            self.heads.entry(key).or_insert_with(HeadPaths::new)
        };
        paint_head(head, kind, at, radius, p);
        // A fresh head glows, less as it goes stale; a dimmed one does not, nor one too
        // small to show a glow round it.
        let strength = if selected {
            1.
        } else if bucket % 2 == 1 {
            0.
        } else {
            1. - (bucket / 2) as f32 / 7.
        };
        if radius >= flowers::RICH && strength >= FAINTEST_GLOW {
            self.glows.push(Glow {
                at: p(at.0, at.1),
                r: radius,
                key: (!selected).then_some(key),
                strength,
            });
        }
    }

    pub(super) fn paint(self, colors: PlantColors, selected: bool, window: &mut Window) {
        for (bucket, foliage) in self.foliage {
            if let Ok(path) = foliage.build() {
                window.paint_path(path, bucket_color(bucket, colors));
            }
        }
        // The bloom lies under every head and over the foliage, so a head stays crisp in
        // its own light.
        let bloom = colors.day.bloom();
        if bloom > 0. {
            for glow in &self.glows {
                let color = glow
                    .key
                    .map_or(colors.accent, |key| head_colors(key, colors).0);
                paint_glow(glow, color.opacity(bloom * glow.strength), window);
            }
        }
        for (key, head) in self.heads {
            let (petals, eye) = head_colors(key, colors);
            for (path, color) in head.tones(petals, eye) {
                if let Ok(path) = path.build() {
                    window.paint_path(path, color);
                }
            }
        }
        if selected {
            if let Ok(path) = self.selected.build() {
                window.paint_path(path, colors.accent);
            }
            let kind = self.selected_kind.unwrap_or(Kind::Rose);
            let eye = centre_tone(kind, colors.accent, colors.centre);
            for (path, color) in self.selected_head.tones(colors.accent, eye) {
                if let Ok(path) = path.build() {
                    window.paint_path(path, color);
                }
            }
        }
    }

    /// How many paths a frame of these plants paints, for the bound the tests pin.
    #[cfg(test)]
    pub(super) fn batches(&self) -> usize {
        self.foliage.len() + 2 * self.heads.len() + 3
    }

    /// How many heads glow this frame.
    #[cfg(test)]
    pub(super) fn glows(&self) -> usize {
        self.glows.len()
    }
}

/// One head's bloom: a soft disc a little smaller than the head, blurred out to about two
/// and a half radii, so the light hugs the flower and fades before the next one.
fn paint_glow(glow: &Glow, color: Hsla, window: &mut Window) {
    let halo = px(glow.r * 0.85);
    let corner = point(halo, halo);
    window.paint_drop_shadows(
        Bounds::from_corners(glow.at - corner, glow.at + corner),
        Corners::all(halo),
        &[BoxShadow {
            color,
            offset: point(px(0.), px(0.)),
            blur_radius: px(glow.r * 0.9),
            spread_radius: px(0.),
            inset: false,
        }],
    );
}
