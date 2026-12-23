//! Flat shapes. A polygon is a list of points in order around its edge (the last point is
//! not repeated); only X and Y are used, and Z is carried over from the first point.
//! The hard geometry (offsets of polygons with corners, self-overlaps) is done by the
//! `i_overlay` crate, which works in exact integer arithmetic internally.

use crate::{add_branch, boolean, num, point, spec};
use i_overlay::mesh::float::outline::offset::OutlineOffset;
use i_overlay::mesh::float::style::{LineJoin, OutlineStyle};
use knotwork_core::{
    Catalog, ComponentError, Point3, PortSpec, Value,
    ValueType::{Bool, Number, Point},
};

fn area(ring: &[[f64; 2]]) -> f64 {
    let n = ring.len();
    (0..n)
        .map(|i| {
            let (a, b) = (ring[i], ring[(i + 1) % n]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum::<f64>()
        / 2.0
}

/// The corners of a flat polygon with its signed area (positive when counter-clockwise).
pub(crate) fn polygon(list: &[Value], what: &str) -> Result<(Vec<Point3>, f64), ComponentError> {
    let pts: Vec<Point3> = list.iter().map(point).collect::<Result<_, _>>()?;
    if pts.len() < 3 {
        return Err(format!("{what} needs 3 or more points, got {}", pts.len()).into());
    }
    let twice: f64 = (0..pts.len())
        .map(|i| {
            let (a, b) = (&pts[i], &pts[(i + 1) % pts.len()]);
            a.x * b.y - b.x * a.y
        })
        .sum();
    if twice.abs() < 1e-12 {
        return Err(format!("{what}: the points are in a straight line or on top of each other, so they enclose no area").into());
    }
    Ok((pts, twice / 2.0))
}

pub fn register(c: &mut Catalog) {
    add_branch(
        c,
        spec(
            "polygon_area",
            "Polygon Area",
            "polygons",
            "The area enclosed by a flat polygon, using only X and Y. The corners go in order around the edge; either direction works. Fails for fewer than 3 points or points that enclose no area.",
            &[
                "area of shape",
                "surface of polygon",
                "how big",
                "floor area",
                "size of outline",
            ],
            vec![
                PortSpec::new(
                    "points",
                    Point,
                    "Corners in order around the polygon (3 or more)",
                )
                .as_list(),
            ],
            vec![PortSpec::new("area", Number, "The area, always positive")],
        ),
        |args| {
            let (_, a) = polygon(args[0], "polygon_area")?;
            Ok(vec![vec![Value::Number(a.abs())]])
        },
    );

    add_branch(
        c,
        spec(
            "polygon_centroid",
            "Polygon Centroid",
            "polygons",
            "The centre of mass of a flat polygon's area, using X and Y. Z is taken from the first point. Fails for fewer than 3 points or points that enclose no area.",
            &[
                "centre of polygon",
                "center of shape",
                "balance point",
                "middle of outline",
                "centre of mass",
            ],
            vec![
                PortSpec::new(
                    "points",
                    Point,
                    "Corners in order around the polygon (3 or more)",
                )
                .as_list(),
            ],
            vec![PortSpec::new("centroid", Point, "The centroid")],
        ),
        |args| {
            let (p, a) = polygon(args[0], "polygon_centroid")?;
            let (mut cx, mut cy) = (0.0, 0.0);
            for i in 0..p.len() {
                let (u, v) = (&p[i], &p[(i + 1) % p.len()]);
                let cross = u.x * v.y - v.x * u.y;
                cx += (u.x + v.x) * cross;
                cy += (u.y + v.y) * cross;
            }
            Ok(vec![vec![Value::Point(Point3::new(
                cx / (6.0 * a),
                cy / (6.0 * a),
                p[0].z,
            ))]])
        },
    );

    add_branch(
        c,
        spec(
            "offset_polygon",
            "Offset Polygon",
            "polygons",
            "Grows or shrinks a flat polygon by a distance, keeping its shape. A positive distance grows it outward, a negative one shrinks it inward. Sharp corners stay sharp unless round_corners is on. If the result splits into several pieces, the largest is returned; if it disappears, that is an error. Z is taken from the first point.",
            &[
                "offset curve",
                "inset",
                "outset",
                "grow polygon",
                "shrink polygon",
                "buffer",
                "margin",
                "wall thickness",
                "parallel curve",
                "expand",
                "contour offset",
            ],
            vec![
                PortSpec::new(
                    "points",
                    Point,
                    "Corners in order around the polygon (3 or more)",
                )
                .as_list(),
                PortSpec::new(
                    "distance",
                    Number,
                    "How far to move the edges; negative goes inward",
                )
                .with_default(Value::Number(1.0)),
                PortSpec::new(
                    "round_corners",
                    Bool,
                    "Round the corners of a grown polygon instead of keeping them sharp",
                )
                .with_default(Value::Bool(false)),
            ],
            vec![PortSpec::new(
                "points",
                Point,
                "Corners of the offset polygon",
            )],
        ),
        |args| {
            let corners: Vec<Point3> = args[0].iter().map(point).collect::<Result<_, _>>()?;
            let (d, round) = (num(&args[1][0])?, boolean(&args[2][0])?);
            if corners.len() < 3 {
                return Err(
                    format!("a polygon needs 3 or more points, got {}", corners.len()).into(),
                );
            }
            if !d.is_finite() {
                return Err("distance must be a finite number".into());
            }
            let ring: Vec<[f64; 2]> = corners.iter().map(|p| [p.x, p.y]).collect();
            let join = if round {
                LineJoin::Round(0.2)
            } else {
                LineJoin::Miter(0.1)
            };
            let style = OutlineStyle::new(d).line_join(join);
            let shapes = ring.outline(&style);
            let best = shapes
                .iter()
                .filter_map(|shape| shape.first())
                .max_by(|a, b| area(a).abs().total_cmp(&area(b).abs()))
                .ok_or("the polygon disappears at this distance")?;
            let z = corners[0].z;
            Ok(vec![
                best.iter()
                    .map(|p| Value::Point(Point3::new(p[0], p[1], z)))
                    .collect(),
            ])
        },
    );
}
