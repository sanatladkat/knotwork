use crate::{add, num, point, spec};
use gh_core::{
    Catalog, Point3, PortSpec, Value,
    ValueType::{Line, Number, Point},
};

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
}
