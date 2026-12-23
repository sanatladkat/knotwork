//! Fitting things into a space. `nest_rectangles` lays rectangular parts onto sheets and
//! counts the sheets. `pack_circles` places circles of given radii inside a flat
//! polygon so that none overlap and none cross the edge. It is greedy, not optimal: it
//! places the biggest circles first, each at the lowest open spot where it touches the
//! edge or other circles. Circles that no longer fit are counted, never squeezed in.

use crate::polygons::polygon;
use crate::{add_branch, boolean, num, numbers, spec};
use knotwork_core::{
    Catalog, Point3, PortSpec, Value,
    ValueType::{Bool, Number, Point},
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

// ---------- nesting rectangles on sheets ----------

const MAX_PARTS: usize = 500;

#[derive(Clone, Copy)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

/// One sheet and the free rectangles left on it (the "maximal rectangles" method).
struct Sheet {
    free: Vec<Rect>,
    eps: f64,
}

impl Sheet {
    fn new(w: f64, h: f64, eps: f64) -> Self {
        Sheet {
            free: vec![Rect {
                x: 0.0,
                y: 0.0,
                w,
                h,
            }],
            eps,
        }
    }

    /// The free rectangle where a w by h part fits with the least space left over on its
    /// shorter side, with that leftover, or None.
    fn find(&self, w: f64, h: f64) -> Option<(Rect, [f64; 2])> {
        let mut best: Option<(Rect, [f64; 2])> = None;
        for f in &self.free {
            if f.w + self.eps >= w && f.h + self.eps >= h {
                let (dw, dh) = (f.w - w, f.h - h);
                let score = [dw.min(dh), dw.max(dh)];
                let better = match &best {
                    None => true,
                    Some((_, b)) => {
                        score[0] < b[0] - self.eps
                            || ((score[0] - b[0]).abs() <= self.eps && score[1] < b[1] - self.eps)
                    }
                };
                if better {
                    best = Some((
                        Rect {
                            x: f.x,
                            y: f.y,
                            w,
                            h,
                        },
                        score,
                    ));
                }
            }
        }
        best
    }

    fn place(&mut self, p: Rect) {
        let e = self.eps;
        let mut next: Vec<Rect> = Vec::new();
        for f in self.free.drain(..) {
            let apart = p.x >= f.x + f.w - e
                || p.x + p.w <= f.x + e
                || p.y >= f.y + f.h - e
                || p.y + p.h <= f.y + e;
            if apart {
                next.push(f);
                continue;
            }
            if p.x > f.x + e {
                next.push(Rect {
                    x: f.x,
                    y: f.y,
                    w: p.x - f.x,
                    h: f.h,
                });
            }
            if p.x + p.w < f.x + f.w - e {
                next.push(Rect {
                    x: p.x + p.w,
                    y: f.y,
                    w: f.x + f.w - (p.x + p.w),
                    h: f.h,
                });
            }
            if p.y > f.y + e {
                next.push(Rect {
                    x: f.x,
                    y: f.y,
                    w: f.w,
                    h: p.y - f.y,
                });
            }
            if p.y + p.h < f.y + f.h - e {
                next.push(Rect {
                    x: f.x,
                    y: p.y + p.h,
                    w: f.w,
                    h: f.y + f.h - (p.y + p.h),
                });
            }
        }
        // drop any rectangle that lies inside another
        let keep: Vec<bool> = (0..next.len())
            .map(|i| {
                !(0..next.len()).any(|j| {
                    j != i
                        && next[j].x <= next[i].x + e
                        && next[j].y <= next[i].y + e
                        && next[j].x + next[j].w >= next[i].x + next[i].w - e
                        && next[j].y + next[j].h >= next[i].y + next[i].h - e
                        && (j < i || next[j].w > next[i].w + e || next[j].h > next[i].h + e)
                })
            })
            .collect();
        self.free = next
            .into_iter()
            .zip(keep)
            .filter(|(_, k)| *k)
            .map(|(r, _)| r)
            .collect();
    }
}

/// Where one part went: which sheet, its lower-left corner there, its size as placed, and
/// whether it was turned a quarter.
#[derive(Clone, Copy)]
struct Slot {
    sheet: usize,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    turned: bool,
}

/// Lays the parts on sheets in the given order. Parts are inflated by the gap, and so is the
/// sheet, which leaves exactly one gap between neighbours and none needed at the sheet edge.
fn nest_in_order(
    order: &[usize],
    parts: &[[f64; 2]],
    sheet: [f64; 2],
    gap: f64,
    rotate: bool,
    eps: f64,
) -> (Vec<Slot>, usize) {
    let mut sheets: Vec<Sheet> = Vec::new();
    let mut slots = vec![
        Slot {
            sheet: 0,
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
            turned: false
        };
        parts.len()
    ];
    for &i in order {
        let [w, h] = parts[i];
        let mut options = vec![(w, h, false)];
        if rotate && (w - h).abs() > eps {
            options.push((h, w, true));
        }
        let mut chosen: Option<(usize, Rect, [f64; 2], f64, f64, bool)> = None;
        'sheets: for (si, sh) in sheets.iter().enumerate() {
            for &(pw, ph, turned) in &options {
                if let Some((r, score)) = sh.find(pw + gap, ph + gap) {
                    let better = chosen.as_ref().is_none_or(|c| {
                        c.0 == si
                            && (score[0] < c.2[0] - eps
                                || ((score[0] - c.2[0]).abs() <= eps && score[1] < c.2[1] - eps))
                    });
                    if better {
                        chosen = Some((si, r, score, pw, ph, turned));
                    }
                }
            }
            if chosen.is_some() {
                break 'sheets;
            }
        }
        if chosen.is_none() {
            let fresh = Sheet::new(sheet[0] + gap, sheet[1] + gap, eps);
            for &(pw, ph, turned) in &options {
                if let Some((r, score)) = fresh.find(pw + gap, ph + gap) {
                    let better = chosen.as_ref().is_none_or(|c| {
                        score[0] < c.2[0] - eps
                            || ((score[0] - c.2[0]).abs() <= eps && score[1] < c.2[1] - eps)
                    });
                    if better {
                        chosen = Some((sheets.len(), r, score, pw, ph, turned));
                    }
                }
            }
            sheets.push(fresh);
        }
        let (si, r, _, pw, ph, turned) =
            chosen.expect("every part was checked to fit an empty sheet");
        sheets[si].place(Rect {
            x: r.x,
            y: r.y,
            w: pw + gap,
            h: ph + gap,
        });
        slots[i] = Slot {
            sheet: si,
            x: r.x,
            y: r.y,
            w: pw,
            h: ph,
            turned,
        };
    }
    (slots, sheets.len())
}

/// Tries a few orders (biggest area first, longest side, tallest, widest) and keeps the layout
/// that needs the fewest sheets.
fn nest(parts: &[[f64; 2]], sheet: [f64; 2], gap: f64, rotate: bool) -> (Vec<Slot>, usize) {
    let scale = sheet[0].max(sheet[1]).max(1.0);
    let eps = 1e-9 * scale;
    let keys: [fn(&[f64; 2]) -> f64; 4] = [|p| p[0] * p[1], |p| p[0].max(p[1]), |p| p[1], |p| p[0]];
    let mut best: Option<(Vec<Slot>, usize)> = None;
    for key in keys {
        let mut order: Vec<usize> = (0..parts.len()).collect();
        order.sort_by(|&a, &b| key(&parts[b]).total_cmp(&key(&parts[a])));
        let got = nest_in_order(&order, parts, sheet, gap, rotate, eps);
        if best.as_ref().is_none_or(|b| got.1 < b.1) {
            best = Some(got);
        }
    }
    best.expect("there is at least one order")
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

    add_branch(
        c,
        spec(
            "nest_rectangles",
            "Nest Rectangles",
            "polygons",
            "Lays rectangular parts onto sheets of one size and tells you how many sheets you need. Give each part's width and height as two lists of the same length. Parts never overlap, never leave the sheet and keep the gap between them. It is a quick standard fit (best short side), not the best possible, and it always gives the same answer for the same input. With rotate on, a part may be turned a quarter to fit. A part bigger than the sheet is an error. At most 500 parts. Each sheet has its own corner at 0, 0; the sheet number says which sheet a part is on.",
            &[
                "nesting",
                "how many sheets",
                "sheet count",
                "cutting layout",
                "pack rectangles",
                "plywood sheets",
                "bin packing",
                "cut list",
                "fit parts on stock",
            ],
            vec![
                PortSpec::new("widths", Number, "The width of each part, all above 0").as_list(),
                PortSpec::new(
                    "heights",
                    Number,
                    "The height of each part, all above 0, one per width",
                )
                .as_list(),
                PortSpec::new("sheet_width", Number, "Width of one sheet"),
                PortSpec::new("sheet_height", Number, "Height of one sheet"),
                PortSpec::new(
                    "gap",
                    Number,
                    "Clear space kept between parts, for example the cutter width",
                )
                .with_default(Value::Number(0.0)),
                PortSpec::new(
                    "rotate",
                    Bool,
                    "Allow turning a part a quarter to make it fit",
                )
                .with_default(Value::Bool(false)),
            ],
            vec![
                PortSpec::new(
                    "x",
                    Number,
                    "Left edge of each part on its sheet, in the order the parts were given",
                ),
                PortSpec::new("y", Number, "Bottom edge of each part on its sheet"),
                PortSpec::new(
                    "sheet",
                    Number,
                    "Which sheet each part is on, counting from 0",
                ),
                PortSpec::new(
                    "width",
                    Number,
                    "Width of each part as placed (swapped when it was turned)",
                ),
                PortSpec::new("height", Number, "Height of each part as placed"),
                PortSpec::new(
                    "turned",
                    Number,
                    "1 when the part was turned a quarter, otherwise 0",
                ),
                PortSpec::new("sheets", Number, "How many sheets are needed"),
                PortSpec::new(
                    "used",
                    Number,
                    "The share of the sheets' area the parts cover, from 0 to 1",
                ),
                PortSpec::new(
                    "waste",
                    Number,
                    "The sheet area not covered by parts, in the same units squared",
                ),
            ],
        ),
        |args| {
            let (w, h) = (numbers(args[0])?, numbers(args[1])?);
            let (sw, sh, gap, rotate) = (
                num(&args[2][0])?,
                num(&args[3][0])?,
                num(&args[4][0])?,
                boolean(&args[5][0])?,
            );
            if w.is_empty() {
                return Err("widths is empty, so there is nothing to place".into());
            }
            if w.len() != h.len() {
                return Err(format!(
                    "widths has {} items but heights has {}; each part needs one of each",
                    w.len(),
                    h.len()
                )
                .into());
            }
            if w.len() > MAX_PARTS {
                return Err(format!("at most {MAX_PARTS} parts at a time, got {}", w.len()).into());
            }
            if let Some(i) = (0..w.len())
                .find(|&i| !(w[i].is_finite() && w[i] > 0.0 && h[i].is_finite() && h[i] > 0.0))
            {
                return Err(format!(
                    "every width and height must be above 0, but item {i} is {} by {}",
                    w[i], h[i]
                )
                .into());
            }
            if !(sw.is_finite() && sw > 0.0 && sh.is_finite() && sh > 0.0) {
                return Err(format!(
                    "the sheet must be above 0 in both directions, got {sw} by {sh}"
                )
                .into());
            }
            if !(gap.is_finite() && gap >= 0.0) {
                return Err(format!("gap must be 0 or more, got {gap}").into());
            }
            let tol = 1e-9 * sw.max(sh).max(1.0);
            for i in 0..w.len() {
                let straight = w[i] <= sw + tol && h[i] <= sh + tol;
                let turned = rotate && h[i] <= sw + tol && w[i] <= sh + tol;
                if !(straight || turned) {
                    let hint = if rotate {
                        ""
                    } else {
                        ", even turned a quarter (turn on rotate to allow that)"
                    };
                    return Err(format!(
                        "item {i} is {} by {} and does not fit on a {sw} by {sh} sheet{hint}",
                        w[i], h[i]
                    )
                    .into());
                }
            }
            let parts: Vec<[f64; 2]> = (0..w.len()).map(|i| [w[i], h[i]]).collect();
            let (slots, sheets) = nest(&parts, [sw, sh], gap, rotate);
            let covered: f64 = parts.iter().map(|p| p[0] * p[1]).sum();
            let total = sheets as f64 * sw * sh;
            let col = |f: fn(&Slot) -> f64| -> Vec<Value> {
                slots.iter().map(|s| Value::Number(f(s))).collect()
            };
            Ok(vec![
                col(|s| s.x),
                col(|s| s.y),
                col(|s| s.sheet as f64),
                col(|s| s.w),
                col(|s| s.h),
                col(|s| if s.turned { 1.0 } else { 0.0 }),
                vec![Value::Number(sheets as f64)],
                vec![Value::Number((covered / total).min(1.0))],
                vec![Value::Number((total - covered).max(0.0))],
            ])
        },
    );
}
