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
}
