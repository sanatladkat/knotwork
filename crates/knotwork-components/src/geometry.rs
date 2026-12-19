use crate::{add, line_ends, num, point, spec, whole};
use knotwork_core::{
    Catalog, Point3, PortSpec, Value,
    ValueType::{Line, Number, Point},
};

fn lerp(a: &Point3, b: &Point3, t: f64) -> Point3 {
    Point3::new(
        a.x + (b.x - a.x) * t,
        a.y + (b.y - a.y) * t,
        a.z + (b.z - a.z) * t,
    )
}

pub fn register(c: &mut Catalog) {
    add(
        c,
        spec(
            "construct_point",
            "Construct Point",
            "geometry",
            "Makes a point from X, Y and Z coordinates.",
            &[
                "xyz",
                "vertex",
                "coordinates",
                "create point",
                "position",
                "location",
            ],
            vec![
                PortSpec::new("x", Number, "X coordinate").with_default(Value::Number(0.0)),
                PortSpec::new("y", Number, "Y coordinate").with_default(Value::Number(0.0)),
                PortSpec::new("z", Number, "Z coordinate").with_default(Value::Number(0.0)),
            ],
            vec![PortSpec::new("point", Point, "The point")],
        ),
        |args| {
            Ok(vec![vec![Value::Point(Point3::new(
                num(&args[0])?,
                num(&args[1])?,
                num(&args[2])?,
            ))]])
        },
    );

    add(
        c,
        spec(
            "deconstruct_point",
            "Deconstruct Point",
            "geometry",
            "Splits a point into its X, Y and Z coordinates.",
            &[
                "xyz",
                "coordinates",
                "get x",
                "read position",
                "break apart point",
            ],
            vec![PortSpec::new("point", Point, "The point")],
            vec![
                PortSpec::new("x", Number, "X coordinate"),
                PortSpec::new("y", Number, "Y coordinate"),
                PortSpec::new("z", Number, "Z coordinate"),
            ],
        ),
        |args| {
            let p = point(&args[0])?;
            Ok(vec![
                vec![Value::Number(p.x)],
                vec![Value::Number(p.y)],
                vec![Value::Number(p.z)],
            ])
        },
    );

    add(
        c,
        spec(
            "distance",
            "Distance",
            "geometry",
            "Measures the straight-line distance between two points.",
            &[
                "measure",
                "length between points",
                "how far",
                "separation",
                "gap",
            ],
            vec![
                PortSpec::new("a", Point, "First point"),
                PortSpec::new("b", Point, "Second point"),
            ],
            vec![PortSpec::new(
                "distance",
                Number,
                "Distance between the points",
            )],
        ),
        |args| {
            let d = point(&args[0])?.distance_to(&point(&args[1])?);
            Ok(vec![vec![Value::Number(d)]])
        },
    );

    add(
        c,
        spec(
            "move_point",
            "Move Point",
            "geometry",
            "Moves a point by an offset along X, Y and Z.",
            &[
                "translate",
                "shift point",
                "offset point",
                "displace",
                "nudge",
            ],
            vec![
                PortSpec::new("point", Point, "The point to move"),
                PortSpec::new("dx", Number, "Offset along X").with_default(Value::Number(0.0)),
                PortSpec::new("dy", Number, "Offset along Y").with_default(Value::Number(0.0)),
                PortSpec::new("dz", Number, "Offset along Z").with_default(Value::Number(0.0)),
            ],
            vec![PortSpec::new("point", Point, "The moved point")],
        ),
        |args| {
            let p = point(&args[0])?;
            Ok(vec![vec![Value::Point(Point3::new(
                p.x + num(&args[1])?,
                p.y + num(&args[2])?,
                p.z + num(&args[3])?,
            ))]])
        },
    );

    add(
        c,
        spec(
            "midpoint",
            "Midpoint",
            "geometry",
            "The point halfway between two points.",
            &["center between", "middle", "halfway", "average of points"],
            vec![
                PortSpec::new("a", Point, "First point"),
                PortSpec::new("b", Point, "Second point"),
            ],
            vec![PortSpec::new("point", Point, "The point halfway between")],
        ),
        |args| {
            let (a, b) = (point(&args[0])?, point(&args[1])?);
            Ok(vec![vec![Value::Point(lerp(&a, &b, 0.5))]])
        },
    );

    add(
        c,
        spec(
            "interpolate_point",
            "Interpolate Point",
            "geometry",
            "A point on the straight line through two points. t = 0 gives the first point, t = 1 the second; values outside 0 to 1 go past the ends.",
            &[
                "lerp",
                "blend points",
                "point along line",
                "fraction between",
                "parameter",
            ],
            vec![
                PortSpec::new("a", Point, "First point"),
                PortSpec::new("b", Point, "Second point"),
                PortSpec::new("t", Number, "Position between the points")
                    .with_default(Value::Number(0.5)),
            ],
            vec![PortSpec::new("point", Point, "The interpolated point")],
        ),
        |args| {
            let (a, b, t) = (point(&args[0])?, point(&args[1])?, num(&args[2])?);
            Ok(vec![vec![Value::Point(lerp(&a, &b, t))]])
        },
    );

    add(
        c,
        spec(
            "line",
            "Line",
            "geometry",
            "Makes a straight line segment between two points.",
            &[
                "segment",
                "connect two points",
                "join points",
                "edge",
                "straight",
            ],
            vec![
                PortSpec::new("start", Point, "Start point"),
                PortSpec::new("end", Point, "End point"),
            ],
            vec![PortSpec::new("line", Line, "The line")],
        ),
        |args| {
            Ok(vec![vec![Value::Line {
                start: point(&args[0])?,
                end: point(&args[1])?,
            }]])
        },
    );

    add(
        c,
        spec(
            "line_length",
            "Line Length",
            "geometry",
            "Measures the length of a line segment.",
            &["measure line", "how long", "size of line", "segment length"],
            vec![PortSpec::new("line", Line, "The line")],
            vec![PortSpec::new("length", Number, "The length")],
        ),
        |args| {
            let (a, b) = line_ends(&args[0])?;
            Ok(vec![vec![Value::Number(a.distance_to(&b))]])
        },
    );

    add(
        c,
        spec(
            "divide_line",
            "Divide Line",
            "geometry",
            "Cuts a line into equal segments and returns every division point, both ends included.",
            &[
                "divide curve",
                "subdivide",
                "split evenly",
                "equal parts",
                "points along line",
                "measure",
            ],
            vec![
                PortSpec::new("line", Line, "The line to divide"),
                PortSpec::new(
                    "segments",
                    Number,
                    "Number of equal segments (whole, 1 or more)",
                )
                .with_default(Value::Number(4.0)),
            ],
            vec![PortSpec::new(
                "points",
                Point,
                "segments + 1 points from start to end",
            )],
        ),
        |args| {
            let (a, b) = line_ends(&args[0])?;
            let n = whole(num(&args[1])?, "segments")?;
            if !(1..=1_000_000).contains(&n) {
                return Err(format!("segments must be from 1 to 1000000, got {n}").into());
            }
            let pts = (0..=n)
                .map(|i| Value::Point(lerp(&a, &b, i as f64 / n as f64)))
                .collect();
            Ok(vec![pts])
        },
    );

    let origin = || Value::Point(Point3::new(0.0, 0.0, 0.0));

    add(
        c,
        spec(
            "rotate_point",
            "Rotate Point",
            "geometry",
            "Rotates a point around a vertical axis (parallel to Z) through a centre point. The angle is in radians, counter-clockwise seen from above; height is unchanged.",
            &[
                "rotate",
                "turn",
                "twist",
                "spin",
                "angle",
                "orbit",
                "transform",
                "rotation about z",
            ],
            vec![
                PortSpec::new("point", Point, "The point to rotate"),
                PortSpec::new("center", Point, "The point the axis passes through")
                    .with_default(origin()),
                PortSpec::new(
                    "angle",
                    Number,
                    "Angle in radians (the radians component converts degrees)",
                )
                .with_default(Value::Number(0.0)),
            ],
            vec![PortSpec::new("point", Point, "The rotated point")],
        ),
        |args| {
            let (p, c0, a) = (point(&args[0])?, point(&args[1])?, num(&args[2])?);
            let (s, co) = a.sin_cos();
            let (dx, dy) = (p.x - c0.x, p.y - c0.y);
            Ok(vec![vec![Value::Point(Point3::new(
                c0.x + dx * co - dy * s,
                c0.y + dx * s + dy * co,
                p.z,
            ))]])
        },
    );

    add(
        c,
        spec(
            "scale_point",
            "Scale Point",
            "geometry",
            "Scales a point toward or away from a centre point. A factor of 1 leaves it, 0.5 halves its distance, 2 doubles it, a negative factor flips it through the centre.",
            &[
                "scale",
                "resize",
                "enlarge",
                "shrink",
                "grow",
                "homothety",
                "transform",
                "scale about center",
            ],
            vec![
                PortSpec::new("point", Point, "The point to scale"),
                PortSpec::new("center", Point, "The fixed point of the scaling")
                    .with_default(origin()),
                PortSpec::new("factor", Number, "Scale factor").with_default(Value::Number(1.0)),
            ],
            vec![PortSpec::new("point", Point, "The scaled point")],
        ),
        |args| {
            let (p, c0, f) = (point(&args[0])?, point(&args[1])?, num(&args[2])?);
            Ok(vec![vec![Value::Point(Point3::new(
                c0.x + (p.x - c0.x) * f,
                c0.y + (p.y - c0.y) * f,
                c0.z + (p.z - c0.z) * f,
            ))]])
        },
    );

    add(
        c,
        spec(
            "circle_points",
            "Circle Points",
            "geometry",
            "Evenly spaced points on a circle in the horizontal plane, counter-clockwise, starting on the +X side. The last point is not repeated, so 4 points give a square. Join neighbours with line and shift to draw a polygon.",
            &[
                "polygon",
                "regular polygon",
                "ring",
                "round",
                "circular array",
                "points on circle",
                "floor plan",
                "radial",
            ],
            vec![
                PortSpec::new("radius", Number, "Radius").with_default(Value::Number(1.0)),
                PortSpec::new("count", Number, "How many points (whole, 1 or more)")
                    .with_default(Value::Number(8.0)),
                PortSpec::new("center", Point, "Centre of the circle").with_default(origin()),
            ],
            vec![PortSpec::new(
                "points",
                Point,
                "The points around the circle",
            )],
        ),
        |args| {
            let (r, n, c0) = (
                num(&args[0])?,
                whole(num(&args[1])?, "count")?,
                point(&args[2])?,
            );
            if !(1..=1_000_000).contains(&n) {
                return Err(format!("count must be from 1 to 1000000, got {n}").into());
            }
            let pts = (0..n)
                .map(|i| {
                    let a = std::f64::consts::TAU * i as f64 / n as f64;
                    Value::Point(Point3::new(c0.x + r * a.cos(), c0.y + r * a.sin(), c0.z))
                })
                .collect();
            Ok(vec![pts])
        },
    );

    add(
        c,
        spec(
            "grid",
            "Grid",
            "geometry",
            "A rectangular grid of points in the horizontal plane starting at the origin. Points come row by row: X changes fastest, then Y. Use it for facade panels, floor tiles or any array.",
            &[
                "rectangular grid",
                "array",
                "lattice",
                "matrix of points",
                "panels",
                "tiles",
                "rows and columns",
                "facade grid",
            ],
            vec![
                PortSpec::new("count_x", Number, "Points along X (whole, 1 or more)")
                    .with_default(Value::Number(5.0)),
                PortSpec::new("count_y", Number, "Points along Y (whole, 1 or more)")
                    .with_default(Value::Number(5.0)),
                PortSpec::new("spacing_x", Number, "Distance between points along X")
                    .with_default(Value::Number(1.0)),
                PortSpec::new("spacing_y", Number, "Distance between points along Y")
                    .with_default(Value::Number(1.0)),
            ],
            vec![PortSpec::new(
                "points",
                Point,
                "count_x times count_y points",
            )],
        ),
        |args| {
            let nx = whole(num(&args[0])?, "count_x")?;
            let ny = whole(num(&args[1])?, "count_y")?;
            let (sx, sy) = (num(&args[2])?, num(&args[3])?);
            if nx < 1 || ny < 1 || nx.saturating_mul(ny) > 1_000_000 {
                return Err(
                    format!("count_x and count_y must be 1 or more, with at most 1000000 points in all; got {nx} by {ny}").into(),
                );
            }
            let mut pts = Vec::with_capacity((nx * ny) as usize);
            for j in 0..ny {
                for i in 0..nx {
                    pts.push(Value::Point(Point3::new(i as f64 * sx, j as f64 * sy, 0.0)));
                }
            }
            Ok(vec![pts])
        },
    );
}
