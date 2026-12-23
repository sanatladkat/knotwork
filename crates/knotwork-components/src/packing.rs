//! Fitting things into a space. `pack_circles` places circles of given radii inside a flat
//! polygon so that none overlap and none cross the edge. It is greedy, not optimal: it
//! places the biggest circles first, each at the lowest open spot where it touches the
//! edge or other circles. Circles that no longer fit are counted, never squeezed in.

use crate::polygons::polygon;
use crate::{add_branch, num, numbers, spec};
use knotwork_core::{
    Catalog, Point3, PortSpec, Value,
    ValueType::{Number, Point},
};

const MAX_CIRCLES: usize = 300;
const MAX_CORNERS: usize = 200;

/// Placed circles as (centre, radius).
type Placed = Vec<([f64; 2], f64)>;

struct Edge {
    a: [f64; 2],
    b: [f64; 2],
    /// Unit vector along the edge, and the unit normal pointing into the polygon.
    u: [f64; 2],
    n: [f64; 2],
}

fn dist_to_segment(p: [f64; 2], e: &Edge) -> f64 {
    let (dx, dy) = (e.b[0] - e.a[0], e.b[1] - e.a[1]);
    let len2 = dx * dx + dy * dy;
    let t = (((p[0] - e.a[0]) * dx + (p[1] - e.a[1]) * dy) / len2).clamp(0.0, 1.0);
    (p[0] - (e.a[0] + t * dx)).hypot(p[1] - (e.a[1] + t * dy))
}

fn inside(p: [f64; 2], ring: &[[f64; 2]]) -> bool {
    let mut yes = false;
    let n = ring.len();
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        if (a[1] > p[1]) != (b[1] > p[1])
            && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
        {
            yes = !yes;
        }
    }
    yes
}

/// Where two circles meet (centres `c1`, `c2`, radii `r1`, `r2`): zero, one or two points.
fn circle_circle(c1: [f64; 2], r1: f64, c2: [f64; 2], r2: f64) -> Vec<[f64; 2]> {
    let (dx, dy) = (c2[0] - c1[0], c2[1] - c1[1]);
    let d = dx.hypot(dy);
    if d < 1e-12 || d > r1 + r2 || d < (r1 - r2).abs() {
        return vec![];
    }
    let a = (r1 * r1 - r2 * r2 + d * d) / (2.0 * d);
    let h = (r1 * r1 - a * a).max(0.0).sqrt();
    let (mx, my) = (c1[0] + a * dx / d, c1[1] + a * dy / d);
    vec![
        [mx - h * dy / d, my + h * dx / d],
        [mx + h * dy / d, my - h * dx / d],
    ]
}

/// Where the line through `p` with direction `u` meets the circle (`c`, `r`).
fn line_circle(p: [f64; 2], u: [f64; 2], c: [f64; 2], r: f64) -> Vec<[f64; 2]> {
    let (fx, fy) = (p[0] - c[0], p[1] - c[1]);
    let b = fx * u[0] + fy * u[1];
    let disc = b * b - (fx * fx + fy * fy - r * r);
    if disc < 0.0 {
        return vec![];
    }
    let s = disc.sqrt();
    vec![
        [p[0] + (-b - s) * u[0], p[1] + (-b - s) * u[1]],
        [p[0] + (-b + s) * u[0], p[1] + (-b + s) * u[1]],
    ]
}

/// Where two lines meet, each given as a point and a direction. None when parallel.
fn line_line(p: [f64; 2], u: [f64; 2], q: [f64; 2], v: [f64; 2]) -> Option<[f64; 2]> {
    let cross = u[0] * v[1] - u[1] * v[0];
    if cross.abs() < 1e-12 {
        return None;
    }
    let t = ((q[0] - p[0]) * v[1] - (q[1] - p[1]) * v[0]) / cross;
    Some([p[0] + t * u[0], p[1] + t * u[1]])
}

/// Which open spot a circle takes, when several touch the edge or other circles.
/// Each rule orders the spots by a pair of numbers, smaller first.
fn key(rule: usize, c: [f64; 2], middle: [f64; 2]) -> [f64; 2] {
    match rule {
        0 => [c[1], c[0]],                                       // lowest, then leftmost
        1 => [c[0], c[1]],                                       // leftmost, then lowest
        2 => [c[0] + c[1], c[1]],                                // nearest the lower-left corner
        _ => [(c[0] - middle[0]).hypot(c[1] - middle[1]), c[1]], // nearest the middle
    }
}
const RULES: usize = 4;

/// Packs with every rule and keeps the one that covers the most area.
fn pack(radii: &[f64], ring: &[[f64; 2]], gap: f64) -> (Placed, usize) {
    let area = |p: &Placed| p.iter().map(|(_, r)| r * r).sum::<f64>();
    let mut best: Option<(Placed, usize)> = None;
    for rule in 0..RULES {
        let got = pack_with(radii, ring, gap, rule);
        if best
            .as_ref()
            .is_none_or(|b| area(&got.0) > area(&b.0) + 1e-12)
        {
            best = Some(got);
        }
    }
    best.expect("there is at least one rule")
}

/// Greedy placement with one rule. Returns the placed circles as (centre, radius), biggest
/// first, and how many of the requested circles did not fit.
fn pack_with(radii: &[f64], ring: &[[f64; 2]], gap: f64, rule: usize) -> (Placed, usize) {
    let n = ring.len();
    let edges: Vec<Edge> = (0..n)
        .map(|i| {
            let (a, b) = (ring[i], ring[(i + 1) % n]);
            let len = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-300);
            let u = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
            Edge {
                a,
                b,
                u,
                n: [-u[1], u[0]],
            }
        })
        .collect();
    let scale = ring
        .iter()
        .flat_map(|p| p.iter())
        .fold(0.0_f64, |m, v| m.max(v.abs()))
        .max(1.0);
    let eps = 1e-9 * scale;
    let (lo, hi) = ring
        .iter()
        .fold(([f64::MAX; 2], [f64::MIN; 2]), |(lo, hi), p| {
            (
                [lo[0].min(p[0]), lo[1].min(p[1])],
                [hi[0].max(p[0]), hi[1].max(p[1])],
            )
        });
    let middle = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];

    let mut order: Vec<f64> = radii.to_vec();
    order.sort_by(|a, b| b.total_cmp(a));

    let mut placed: Vec<([f64; 2], f64)> = Vec::new();
    let mut left_out = 0;
    for &r in &order {
        let d = r + gap;
        let ok = |c: [f64; 2], placed: &[([f64; 2], f64)]| {
            inside(c, ring)
                && edges.iter().all(|e| dist_to_segment(c, e) >= d - eps)
                && placed
                    .iter()
                    .all(|(pc, pr)| (c[0] - pc[0]).hypot(c[1] - pc[1]) >= pr + d - eps)
        };
        let mut best: Option<[f64; 2]> = None;
        let mut consider = |c: [f64; 2], placed: &[([f64; 2], f64)]| {
            if !(c[0].is_finite() && c[1].is_finite()) || !ok(c, placed) {
                return;
            }
            let k = key(rule, c, middle);
            let better = match best {
                None => true,
                Some(b) => {
                    let kb = key(rule, b, middle);
                    if (kb[0] - k[0]).abs() > eps {
                        k[0] < kb[0]
                    } else {
                        k[1] < kb[1] - eps
                    }
                }
            };
            if better {
                best = Some(c);
            }
        };
        let shifted = |e: &Edge| [e.a[0] + e.n[0] * d, e.a[1] + e.n[1] * d];
        // touching two edges
        for i in 0..n {
            for j in (i + 1)..n {
                if let Some(c) = line_line(
                    shifted(&edges[i]),
                    edges[i].u,
                    shifted(&edges[j]),
                    edges[j].u,
                ) {
                    consider(c, &placed);
                }
            }
        }
        // touching an edge and a circle
        for (pc, pr) in &placed {
            for e in &edges {
                for c in line_circle(shifted(e), e.u, *pc, pr + d) {
                    consider(c, &placed);
                }
            }
        }
        // touching two circles
        for i in 0..placed.len() {
            for j in (i + 1)..placed.len() {
                let ((c1, r1), (c2, r2)) = (placed[i], placed[j]);
                for c in circle_circle(c1, r1 + d, c2, r2 + d) {
                    consider(c, &placed);
                }
            }
        }
        match best {
            Some(c) => placed.push((c, r)),
            None => left_out += 1,
        }
    }
    (placed, left_out)
}

pub fn register(c: &mut Catalog) {
    add_branch(
        c,
        spec(
            "pack_circles",
            "Pack Circles",
            "polygons",
            "Fits circles of the radii you give inside a flat polygon (X and Y only), biggest first, so that no two overlap and none crosses the edge. It is a quick greedy fit, not the best possible one: it tries four ways of choosing each spot and keeps the one that fits the most. It always gives the same answer for the same input. Circles that no longer fit are counted in left_out, never squeezed in. At most 300 circles and 200 corners.",
            &[
                "circle packing",
                "fit circles in a shape",
                "how many circles fit",
                "pack discs",
                "place circles without overlap",
                "fill area with circles",
                "bubbles",
                "nesting circles",
            ],
            vec![
                PortSpec::new("radii", Number, "The radius of each circle, all above 0").as_list(),
                PortSpec::new(
                    "boundary",
                    Point,
                    "Corners in order around the polygon the circles must stay inside (3 or more)",
                )
                .as_list(),
                PortSpec::new(
                    "gap",
                    Number,
                    "The smallest clear space between circles, and between a circle and the edge",
                )
                .with_default(Value::Number(0.0)),
            ],
            vec![
                PortSpec::new(
                    "centres",
                    Point,
                    "Centre of each circle that fitted, biggest circle first",
                ),
                PortSpec::new(
                    "radii",
                    Number,
                    "The radius of each circle that fitted, in the same order",
                ),
                PortSpec::new("placed", Number, "How many circles fitted"),
                PortSpec::new("left_out", Number, "How many circles did not fit"),
                PortSpec::new(
                    "filled",
                    Number,
                    "The share of the polygon's area the circles cover, from 0 to 1",
                ),
            ],
        ),
        |args| {
            let radii = numbers(args[0])?;
            let gap = num(&args[2][0])?;
            if radii.is_empty() {
                return Err("radii is empty, so there is nothing to place".into());
            }
            if radii.len() > MAX_CIRCLES {
                return Err(format!(
                    "at most {MAX_CIRCLES} circles at a time, got {}",
                    radii.len()
                )
                .into());
            }
            if let Some(i) = radii.iter().position(|r| !(r.is_finite() && *r > 0.0)) {
                return Err(format!(
                    "every radius must be above 0, but item {} is {}",
                    i, radii[i]
                )
                .into());
            }
            if !(gap.is_finite() && gap >= 0.0) {
                return Err(format!("gap must be 0 or more, got {gap}").into());
            }
            if args[1].len() > MAX_CORNERS {
                return Err(format!(
                    "the boundary has {} corners; at most {MAX_CORNERS}",
                    args[1].len()
                )
                .into());
            }
            let (corners, area) = polygon(args[1], "pack_circles")?;
            let z = corners[0].z;
            let mut ring: Vec<[f64; 2]> = corners.iter().map(|p| [p.x, p.y]).collect();
            if area < 0.0 {
                ring.reverse();
            }
            let (placed, left_out) = pack(&radii, &ring, gap);
            let covered: f64 = placed
                .iter()
                .map(|(_, r)| std::f64::consts::PI * r * r)
                .sum();
            Ok(vec![
                placed
                    .iter()
                    .map(|(c, _)| Value::Point(Point3::new(c[0], c[1], z)))
                    .collect(),
                placed.iter().map(|(_, r)| Value::Number(*r)).collect(),
                vec![Value::Number(placed.len() as f64)],
                vec![Value::Number(left_out as f64)],
                vec![Value::Number((covered / area.abs()).min(1.0))],
            ])
        },
    );
}
