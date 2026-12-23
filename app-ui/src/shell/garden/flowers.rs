//! The flower: one construction for every kind, in flat fills like the rest of the app.
//!
//! A head is its silhouette and its centre, two solid colours and no shading. The three
//! kinds differ in the silhouette and the centre, so they read as one family: a rose is
//! five rounded lobes round a pale centre, a lily a slim six-point star round a tiny one, a
//! sunflower a ring of ten petals round a dark seed disc. A stem is a tapered shape that
//! scales with the world, and a leaf a pointed oval that rises from it. Every piece is a
//! handful of corners: paint cost follows vertices, so far-off heads shed their detail first.

use super::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::OnceLock;

/// The outline of a head: lobes round it, or points out of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Outline {
    /// `lobes` rounded petals; `depth` is how far a valley dips, as a share of the
    /// radius (0 is a circle).
    Scallop { lobes: usize, depth: f32 },
    /// `points` pointed petals; `valley` is how deep between two tips the outline
    /// dips, as a share of the radius (1 is a circle).
    Star { points: usize, valley: f32 },
}

impl Outline {
    /// How many corners the outline has: a scallop gets four to a lobe up close and two
    /// from afar.
    pub(super) fn corners(self, rich: bool) -> usize {
        match self {
            Self::Scallop { lobes, .. } => lobes * if rich { 4 } else { 2 },
            Self::Star { points, .. } => points * 2,
        }
    }

    /// Corner `i` of `n`, as an offset from the centre. The first lobe or point is at
    /// the top.
    pub(super) fn corner(self, i: usize, n: usize, r: f32) -> (f32, f32) {
        let (angle, radius) = match self {
            Self::Scallop { lobes, depth } => {
                let per = n / lobes;
                // A valley, then up to the tip and back down: tips at the top of a lobe.
                let k = (i % per) as f32 / per as f32;
                let angle = -FRAC_PI_2 - PI / lobes as f32 + TAU * i as f32 / n as f32;
                (angle, 1. - depth * (1. + (TAU * k).cos()))
            }
            Self::Star { points, valley } => {
                let angle = -FRAC_PI_2 + PI * i as f32 / points as f32;
                (angle, if i.is_multiple_of(2) { 1. } else { valley })
            }
        };
        (r * radius * angle.cos(), r * radius * angle.sin())
    }

    /// The radius of the deepest valley, as a share of the radius.
    #[cfg(test)]
    pub(super) fn valley(self) -> f32 {
        match self {
            Self::Scallop { depth, .. } => 1. - 2. * depth,
            Self::Star { valley, .. } => valley,
        }
    }
}

/// What makes a kind of head itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Shape {
    pub(super) outline: Outline,
    /// The centre: its radius (a share of the head's) and its corners.
    pub(super) eye: f32,
    pub(super) eye_sides: usize,
}

impl Kind {
    pub(super) fn shape(self) -> Shape {
        match self {
            // Puffy rounded lobes round a small pale centre.
            Self::Rose => Shape {
                outline: Outline::Scallop {
                    lobes: 5,
                    depth: 0.2,
                },
                eye: 0.3,
                eye_sides: 6,
            },
            // A slim star: long pointed petals and a tiny centre.
            Self::Lily => Shape {
                outline: Outline::Star {
                    points: 6,
                    valley: 0.36,
                },
                eye: 0.22,
                eye_sides: 6,
            },
            // A spiky ring round a big dark disc.
            Self::Sunflower => Shape {
                outline: Outline::Star {
                    points: 10,
                    valley: 0.62,
                },
                eye: 0.46,
                eye_sides: 8,
            },
        }
    }
}

/// A head's two fills, one batch each: the petals and the centre.
pub(super) struct HeadPaths {
    petals: PathBuilder,
    eye: PathBuilder,
}

impl HeadPaths {
    pub(super) fn new() -> Self {
        Self {
            petals: solid_fill(),
            eye: solid_fill(),
        }
    }

    /// The paths with the colour each is painted in.
    pub(super) fn tones(self, petals: Hsla, eye: Hsla) -> [(PathBuilder, Hsla); 2] {
        [(self.petals, petals), (self.eye, eye)]
    }
}

/// `color` in shade: darker and less saturated, so a yellow turns to a seed head's brown.
/// A share of its lightness, not a fixed step, so a light theme's darker flowers do not
/// go black.
pub(super) fn deep_tone(color: Hsla) -> Hsla {
    Hsla {
        s: color.s * 0.72,
        l: color.l * 0.6,
        ..color
    }
}

/// The colour of a head's centre, given its petals' (`petals`, faded with age and dimmed
/// as the head is) and the pale centre colour (`pale`, the sunflower's yellow, faded the
/// same way). A sunflower's disc is its petals in shade; a rose's and a lily's centre is
/// the pale colour, kept a step lighter than the petals so it still reads once both have
/// faded to the gray.
pub(super) fn centre_tone(kind: Kind, petals: Hsla, pale: Hsla) -> Hsla {
    match kind {
        Kind::Sunflower => deep_tone(petals),
        Kind::Rose | Kind::Lily => Hsla {
            l: pale.l.max((petals.l + 0.12).min(0.95)),
            a: petals.a,
            ..pale
        },
    }
}

/// Smaller than this the head is a plain diamond; smaller than [`RICH`] a rose's lobes
/// round off with fewer corners, and no head glows.
const SMALLEST: f32 = 3.2;
pub(super) const RICH: f32 = 5.4;

/// A kind's head in corners of a unit radius, built once: every head of the kind is
/// these, scaled and moved. The trigonometry is not redone for every head of every
/// frame.
pub(super) struct Tables {
    /// The silhouette from afar (`[0]`) and up close (`[1]`).
    pub(super) petals: [Vec<(f32, f32)>; 2],
    pub(super) eye: Vec<(f32, f32)>,
}

impl Shape {
    fn tables(self) -> Tables {
        let outline = |rich: bool| {
            let n = self.outline.corners(rich);
            (0..n)
                .map(|i| self.outline.corner(i, n, 1.))
                .collect::<Vec<_>>()
        };
        let eye = (0..self.eye_sides)
            .map(|i| {
                let angle = -FRAC_PI_2 + TAU * i as f32 / self.eye_sides as f32;
                (self.eye * angle.cos(), self.eye * angle.sin())
            })
            .collect();
        Tables {
            petals: [outline(false), outline(true)],
            eye,
        }
    }
}

/// The three kinds' tables, built on first use.
pub(super) fn tables(kind: Kind) -> &'static Tables {
    static TABLES: OnceLock<[Tables; 3]> = OnceLock::new();
    &TABLES.get_or_init(|| Kind::ALL.map(|kind| kind.shape().tables()))[kind as usize]
}

/// A plain diamond: what a head too small for a shape is.
const DIAMOND: [(f32, f32); 4] = [(0., -1.), (1., 0.), (0., 1.), (-1., 0.)];

/// Add a flower head of radius `r` centred on `at`. Path commands, not polygons, so a
/// head allocates nothing.
pub(super) fn paint_head(
    paths: &mut HeadPaths,
    kind: Kind,
    at: (f32, f32),
    r: f32,
    p: &impl Fn(f32, f32) -> Point<Pixels>,
) {
    if r < SMALLEST {
        corners(&mut paths.petals, &DIAMOND, at, r, p);
        return;
    }
    let tables = tables(kind);
    corners(
        &mut paths.petals,
        &tables.petals[usize::from(r >= RICH)],
        at,
        r,
        p,
    );
    corners(&mut paths.eye, &tables.eye, at, r, p);
}

/// A closed polygon of unit corners, scaled by `r` and moved to `(x, y)`.
fn corners(
    path: &mut PathBuilder,
    unit: &[(f32, f32)],
    (x, y): (f32, f32),
    r: f32,
    p: &impl Fn(f32, f32) -> Point<Pixels>,
) {
    let Some((first, rest)) = unit.split_first() else {
        return;
    };
    path.move_to(p(x + first.0 * r, y + first.1 * r));
    for &(dx, dy) in rest {
        path.line_to(p(x + dx * r, y + dy * r));
    }
    path.close();
}

/// The point `t` of the way up a stem (0 at the foot, 1 at the tip): its lean's curve and
/// the wind's bend. Leaves hang from this same point, so they move with the stem.
pub(super) fn stem_point(
    (x, base): (f32, f32),
    top: f32,
    lean: f32,
    bend: (f32, f32),
    t: f32,
) -> (f32, f32) {
    (
        x + lean * (0.8 * t * (1. - t) + t * t) + bend.0 * t * t,
        base + (top - base) * t + bend.1 * t * t,
    )
}

/// The six corners of a tapered stem: the old lean's curve sampled at its foot, middle and
/// tip, each as wide as `half_base` to `half_tip` allows. Up the left side, down the right.
/// `bend` is the wind's push on the tip, sideways and down; it grows with the square of the
/// way up, so the foot stays rooted and the tip moves most.
pub(super) fn stem_corners(
    foot: (f32, f32),
    top: f32,
    lean: f32,
    bend: (f32, f32),
    (half_base, half_tip): (f32, f32),
) -> [(f32, f32); 6] {
    let at = |t: f32| {
        let (x, y) = stem_point(foot, top, lean, bend, t);
        (x, y, half_base + (half_tip - half_base) * t)
    };
    let [a, b, c] = [at(0.), at(0.5), at(1.)];
    [
        (a.0 - a.2, a.1),
        (b.0 - b.2, b.1),
        (c.0 - c.2, c.1),
        (c.0 + c.2, c.1),
        (b.0 + b.2, b.1),
        (a.0 + a.2, a.1),
    ]
}

/// A tapered stem that scales with the world and ends in a point a head can sit on.
pub(super) fn stem(
    path: &mut PathBuilder,
    foot: (f32, f32),
    top: f32,
    lean: f32,
    bend: (f32, f32),
    half: (f32, f32),
    p: &impl Fn(f32, f32) -> Point<Pixels>,
) {
    let corners = stem_corners(foot, top, lean, bend, half);
    polygon(path, &corners.map(|(x, y)| p(x, y)));
}

/// The six corners of a leaf: a pointed oval from the stem at `(x, y)` out to one `side`
/// (-1 left, 1 right) and up by `rise` radians, `length` long and `width` across at its
/// fullest. The first corner is the foot, the fourth the tip. Clockwise on screen, as the
/// stem is, so where the leaf's foot lies on the stem the two merge (`solid_fill`).
pub(super) fn leaf_corners(
    (x, y): (f32, f32),
    side: f32,
    (length, width): (f32, f32),
    rise: f32,
) -> [(f32, f32); 6] {
    let (dx, dy) = (side * rise.cos(), -rise.sin());
    // Along the leaf (f) and across it (w, in half widths).
    let at = |f: f32, w: f32| {
        (
            x + dx * length * f - dy * width * w,
            y + dy * length * f + dx * width * w,
        )
    };
    [
        at(0., 0.),
        at(0.32, -1.),
        at(0.72, -0.75),
        at(1., 0.),
        at(0.72, 0.75),
        at(0.32, 1.),
    ]
}

pub(super) fn leaf(
    path: &mut PathBuilder,
    foot: (f32, f32),
    side: f32,
    size: (f32, f32),
    rise: f32,
    p: &impl Fn(f32, f32) -> Point<Pixels>,
) {
    let corners = leaf_corners(foot, side, size, rise);
    polygon(path, &corners.map(|(x, y)| p(x, y)));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether `(x, y)` is inside the polygon (even-odd rule).
    fn inside(polygon: &[(f32, f32)], (x, y): (f32, f32)) -> bool {
        let mut inside = false;
        for (i, &(x0, y0)) in polygon.iter().enumerate() {
            let (x1, y1) = polygon[(i + 1) % polygon.len()];
            if (y0 > y) != (y1 > y) && x < x0 + (y - y0) / (y1 - y0) * (x1 - x0) {
                inside = !inside;
            }
        }
        inside
    }

    /// How far `(x, y)` is from the polygon's edge.
    fn edge_distance(polygon: &[(f32, f32)], (x, y): (f32, f32)) -> f32 {
        let mut best = f32::MAX;
        for (i, &(x0, y0)) in polygon.iter().enumerate() {
            let (x1, y1) = polygon[(i + 1) % polygon.len()];
            let (dx, dy) = (x1 - x0, y1 - y0);
            let t = (((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
            best = best.min((x - (x0 + t * dx)).hypot(y - (y0 + t * dy)));
        }
        best
    }

    #[test]
    fn each_kind_has_its_own_silhouette_with_its_centre_inside_it() {
        let shapes = Kind::ALL.map(Kind::shape);
        assert!(shapes[0] != shapes[1] && shapes[1] != shapes[2] && shapes[0] != shapes[2]);
        for kind in Kind::ALL {
            let (shape, t) = (kind.shape(), tables(kind));
            let body = &t.petals[1];
            // A flower has the points or lobes of one: five at least.
            assert!(body.len() >= 12, "{kind:?}");
            // The centre stays inside the head, give or take a sixteenth of the radius: a
            // third of a pixel on a six pixel head.
            for corner in &t.eye {
                assert!(
                    inside(body, *corner) || edge_distance(body, *corner) < 1. / 16.,
                    "{kind:?}: {corner:?} leaves the silhouette"
                );
            }
            // The centre is the middle of the head, so the petals still read round it.
            assert!(shape.eye < shape.outline.valley(), "{kind:?}");
        }
    }

    /// Twice the signed area of a polygon on screen (y grows down): positive is clockwise.
    fn winding(polygon: &[(f32, f32)]) -> f32 {
        (0..polygon.len())
            .map(|i| {
                let ((x0, y0), (x1, y1)) = (polygon[i], polygon[(i + 1) % polygon.len()]);
                x0 * y1 - x1 * y0
            })
            .sum()
    }

    #[test]
    fn every_shape_of_a_plant_winds_the_same_way_so_overlaps_merge() {
        // The batches fill by the non-zero rule: a stem, its leaves on either side and every
        // head turn clockwise, so a leaf over its stem or two heads that touch add up, and
        // no hole is cut where they cross.
        let stem = stem_corners((50., 100.), 60., 8., (6., 1.), (1., 0.5));
        assert!(winding(&stem) > 0.);
        for side in [-1., 1.] {
            for rise in [0.5, 0.62, 0.85] {
                let leaf = leaf_corners((10., 50.), side, (12., 3.), rise);
                assert!(winding(&leaf) > 0., "side {side}, rise {rise}");
            }
        }
        assert!(winding(&DIAMOND) > 0.);
        for kind in Kind::ALL {
            let t = tables(kind);
            for shape in [&t.petals[0], &t.petals[1], &t.eye] {
                assert!(winding(shape) > 0., "{kind:?}");
            }
        }
    }

    #[test]
    fn a_far_head_has_fewer_corners_than_a_near_one() {
        for kind in Kind::ALL {
            let outline = kind.shape().outline;
            assert!(outline.corners(false) <= outline.corners(true));
        }
        // A rose's lobes are the one outline that rounds off with distance.
        let rose = Kind::Rose.shape().outline;
        assert_eq!((rose.corners(false), rose.corners(true)), (10, 20));
    }

    #[test]
    fn a_stem_tapers_to_its_tip_and_follows_the_lean() {
        let [foot_l, mid_l, tip_l, tip_r, mid_r, foot_r] =
            stem_corners((50., 100.), 60., 8., (0., 0.), (1., 0.5));
        let (base_width, tip_width) = (foot_r.0 - foot_l.0, tip_r.0 - tip_l.0);
        assert!((base_width - 2.).abs() < 1e-4 && (tip_width - 1.).abs() < 1e-4);
        // The middle of the stem has bent by the lean's curve, the tip by the whole lean.
        let middle = (mid_l.0 + mid_r.0) / 2.;
        assert!(
            (middle - (50. + 8. * 0.45)).abs() < 1e-4,
            "bends with the lean"
        );
        assert!(
            tip_l.1 < mid_l.1 && mid_l.1 < foot_l.1,
            "the stem rises from foot to tip"
        );
        assert!(
            ((tip_l.0 + tip_r.0) / 2. - 58.).abs() < 1e-4,
            "the tip stands off by the lean"
        );
    }

    #[test]
    fn the_wind_bends_the_tip_most_and_leaves_the_foot_rooted() {
        let calm = stem_corners((50., 100.), 60., 8., (0., 0.), (1., 0.5));
        let blown = stem_corners((50., 100.), 60., 8., (10., 2.), (1., 0.5));
        // Left side: foot, middle, tip; the right side mirrors it.
        let moved = |i: usize| (blown[i].0 - calm[i].0, blown[i].1 - calm[i].1);
        assert_eq!(moved(0), (0., 0.), "the foot does not move");
        let (middle, tip) = (moved(1), moved(2));
        assert!(
            (middle.0 - 2.5).abs() < 1e-4 && (tip.0 - 10.).abs() < 1e-4,
            "a quarter at the middle, all at the tip"
        );
        assert!(tip.1 > 0., "and the tip sinks as it bends");
        assert_eq!(moved(3), tip);
        assert_eq!(moved(5), (0., 0.));
    }

    #[test]
    fn a_leaf_hangs_on_the_bent_stem_not_the_straight_one() {
        let (foot, bend) = ((50., 100.), (10., 2.));
        // The tip of the bent stem is where the whole bend and lean put it.
        assert_eq!(stem_point(foot, 60., 8., bend, 1.), (68., 62.));
        assert_eq!(stem_point(foot, 60., 8., bend, 0.), (50., 100.));
    }

    #[test]
    fn a_leaf_rises_from_the_stem_to_its_own_side() {
        for (side, rise) in [(1., 0.62), (-1., 0.85), (1., 0.5)] {
            let leaf = leaf_corners((10., 50.), side, (12., 3.), rise);
            let tip = leaf[3];
            assert_eq!(leaf[0], (10., 50.), "the foot is on the stem");
            assert!(tip.1 < 50., "a leaf rises, it does not droop");
            assert!(side * (tip.0 - 10.) > 0., "and goes out to its own side");
            assert!((((tip.0 - 10.).powi(2) + (tip.1 - 50.).powi(2)).sqrt() - 12.).abs() < 1e-3);
            // Widest a third of the way along, narrower again at the tip.
            let across =
                |a: (f32, f32), b: (f32, f32)| ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
            assert!((across(leaf[1], leaf[5]) - 6.).abs() < 1e-3);
            assert!(across(leaf[2], leaf[4]) < across(leaf[1], leaf[5]));
        }
    }

    #[test]
    fn a_disc_is_its_petals_in_shade_and_a_pale_centre_stays_lighter_than_its_petals() {
        let pale = Hsla {
            h: 0.14,
            s: 0.9,
            l: 0.7,
            a: 1.,
        };
        for hue in [0., 0.14, 0.38, 0.75] {
            for l in [0.35, 0.5, 0.7, 0.85] {
                for a in [1., 0.35] {
                    let petals = Hsla {
                        h: hue,
                        s: 0.8,
                        l,
                        a,
                    };
                    let disc = centre_tone(Kind::Sunflower, petals, pale);
                    assert!(disc.l < petals.l && disc.h == petals.h && disc.a == a);
                    assert!(disc.s < petals.s, "shade is quieter, not louder");
                    for kind in [Kind::Rose, Kind::Lily] {
                        // Fresh or faded to the gray, the centre is a step lighter than the
                        // petals round it, in the pale colour's hue, dimmed with the head.
                        let centre = centre_tone(kind, petals, pale);
                        assert!(centre.l >= (petals.l + 0.12).min(0.95), "{kind:?} {l}");
                        assert!(centre.h == pale.h && centre.a == a);
                    }
                }
            }
        }
    }
}
