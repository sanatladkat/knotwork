//! Parts for cutting flat sheet material (laser cutters, routers).

use crate::{add, num, spec};
use knotwork_core::{
    Catalog, Point3, PortSpec, Value,
    ValueType::{Number, Point},
};

/// One side of the rectangle: where it starts, which way it runs, which way is outward, how long.
#[derive(Clone, Copy)]
struct Side {
    start: [f64; 2],
    dir: [f64; 2],
    out: [f64; 2],
    len: f64,
}

/// Adds the points of one edge. `start` is the corner it begins at, `dir` runs along the
/// edge, `out` points away from the rectangle. Fingers alternate between sticking out by
/// `depth` and sitting on the edge itself. Mode 1 starts and ends on a finger, mode -1 starts
/// and ends on a notch, mode 0 is a plain straight edge.
fn edge(ring: &mut Vec<[f64; 2]>, side: Side, mode: i32, finger: f64, depth: f64) {
    let Side {
        start,
        dir,
        out,
        len,
    } = side;
    let at = |t: f64, o: f64| {
        [
            start[0] + dir[0] * t + out[0] * o,
            start[1] + dir[1] * t + out[1] * o,
        ]
    };
    if mode == 0 {
        ring.push(at(0.0, 0.0));
        return;
    }
    // an odd number of fingers, so both ends of the edge are the same kind
    let n = (2.0 * ((len / finger - 1.0) / 2.0).round() + 1.0).max(1.0) as usize;
    let w = len / n as f64;
    for i in 0..n {
        let sticks_out = (i % 2 == 0) == (mode == 1);
        let o = if sticks_out { depth } else { 0.0 };
        ring.push(at(w * i as f64, o));
        ring.push(at(w * (i + 1) as f64, o));
    }
}

/// Drops repeated points and points that lie on a straight run (the ring wraps around).
fn tidy(ring: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    let mut pts: Vec<[f64; 2]> = Vec::new();
    for p in ring {
        let same = |a: &[f64; 2]| (a[0] - p[0]).abs() < 1e-9 && (a[1] - p[1]).abs() < 1e-9;
        if !pts.last().is_some_and(same) {
            pts.push(p);
        }
    }
    while pts.len() > 1 && {
        let (a, b) = (pts[0], pts[pts.len() - 1]);
        (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9
    } {
        pts.pop();
    }
    loop {
        let n = pts.len();
        let straight = (0..n).find(|&i| {
            let (a, b, c) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
            ((b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0])).abs() < 1e-9
        });
        match straight {
            Some(i) if n > 3 => {
                pts.remove(i);
            }
            _ => return pts,
        }
    }
}

pub fn register(c: &mut Catalog) {
    let mode = |name: &str, what: &str| {
        PortSpec::new(
            name,
            Number,
            &format!("{what}: 1 = fingers at the ends, -1 = notches at the ends, 0 = straight"),
        )
        .with_default(Value::Number(0.0))
    };
    add(
        c,
        spec(
            "finger_rectangle",
            "Finger Rectangle",
            "fabrication",
            "A flat rectangle with its corner at the origin whose edges can carry finger joints, for boxes cut from sheet material. Fingers stick out by depth (the thickness of the sheet they slot into). Two panels meet cleanly when the same edge length is given 1 on one and -1 on the other. The finger count is the odd number nearest to length divided by finger. Returns the outline corners in counter-clockwise order, starting at the bottom left.",
            &[
                "box joint",
                "finger joint",
                "tab and slot",
                "laser cut box",
                "flat pack",
                "panel",
                "enclosure",
                "crenellated edge",
                "dovetail",
                "tray",
            ],
            vec![
                PortSpec::new("width", Number, "Size along X").with_default(Value::Number(40.0)),
                PortSpec::new("height", Number, "Size along Y").with_default(Value::Number(30.0)),
                PortSpec::new("finger", Number, "Wanted finger length")
                    .with_default(Value::Number(8.0)),
                PortSpec::new(
                    "depth",
                    Number,
                    "How far fingers stick out (sheet thickness)",
                )
                .with_default(Value::Number(3.0)),
                mode("bottom", "Bottom edge"),
                mode("right", "Right edge"),
                mode("top", "Top edge"),
                mode("left", "Left edge"),
            ],
            vec![PortSpec::new("points", Point, "Outline corners in order")],
        ),
        |args| {
            let (w, h, finger, depth) = (
                num(&args[0])?,
                num(&args[1])?,
                num(&args[2])?,
                num(&args[3])?,
            );
            if !(w > 0.0 && h > 0.0 && w.is_finite() && h.is_finite()) {
                return Err("width and height must be positive".into());
            }
            if !(finger > 0.0 && finger.is_finite()) {
                return Err("finger must be a positive length".into());
            }
            if w / finger > 10_000.0 || h / finger > 10_000.0 {
                return Err(format!(
                    "finger {finger} is too small for these panels: an edge would need more than 10000 fingers"
                )
                .into());
            }
            if !(depth >= 0.0 && depth.is_finite()) {
                return Err("depth must be zero or more".into());
            }
            let mut modes = [0i32; 4];
            for (m, a) in modes.iter_mut().zip(&args[4..8]) {
                *m = match num(a)? {
                    1.0 => 1,
                    -1.0 => -1,
                    0.0 => 0,
                    v => return Err(format!("an edge setting must be 1, -1 or 0, got {v}").into()),
                };
            }
            let mut ring = Vec::new();
            // bottom, right, top, left: start corner, direction, outward side, length
            let side = |start, dir, out, len| Side {
                start,
                dir,
                out,
                len,
            };
            let sides = [
                side([0.0, 0.0], [1.0, 0.0], [0.0, -1.0], w),
                side([w, 0.0], [0.0, 1.0], [1.0, 0.0], h),
                side([w, h], [-1.0, 0.0], [0.0, 1.0], w),
                side([0.0, h], [0.0, -1.0], [-1.0, 0.0], h),
            ];
            for i in 0..4 {
                // two fingers meeting at a corner share a square corner instead of a diagonal
                let prev = (i + 3) % 4;
                if modes[prev] == 1 && modes[i] == 1 {
                    let (s, o_prev, o) = (sides[i].start, sides[prev].out, sides[i].out);
                    ring.push([
                        s[0] + depth * (o_prev[0] + o[0]),
                        s[1] + depth * (o_prev[1] + o[1]),
                    ]);
                }
                edge(&mut ring, sides[i], modes[i], finger, depth);
            }
            Ok(vec![
                tidy(ring)
                    .into_iter()
                    .map(|p| Value::Point(Point3::new(p[0], p[1], 0.0)))
                    .collect(),
            ])
        },
    );
}
