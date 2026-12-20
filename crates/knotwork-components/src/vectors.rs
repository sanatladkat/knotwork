use crate::{add, num, point, spec, vector};
use knotwork_core::{
    Catalog, Point3, PortSpec, Value,
    ValueType::{Number, Point, Vector},
};

fn zero() -> Value {
    Value::Vector(Point3::new(0.0, 0.0, 0.0))
}

fn len(v: &Point3) -> f64 {
    (v.x * v.x + v.y * v.y + v.z * v.z).sqrt()
}

pub fn register(c: &mut Catalog) {
    add(
        c,
        spec(
            "vector",
            "Vector",
            "vectors",
            "Makes a vector (a direction and size, not a position) from X, Y and Z parts.",
            &[
                "direction",
                "offset",
                "displacement",
                "xyz vector",
                "create vector",
                "arrow",
            ],
            vec![
                PortSpec::new("x", Number, "X part").with_default(Value::Number(0.0)),
                PortSpec::new("y", Number, "Y part").with_default(Value::Number(0.0)),
                PortSpec::new("z", Number, "Z part").with_default(Value::Number(0.0)),
            ],
            vec![PortSpec::new("vector", Vector, "The vector")],
        ),
        |args| {
            Ok(vec![vec![Value::Vector(Point3::new(
                num(&args[0])?,
                num(&args[1])?,
                num(&args[2])?,
            ))]])
        },
    );

    add(
        c,
        spec(
            "deconstruct_vector",
            "Deconstruct Vector",
            "vectors",
            "Splits a vector into its X, Y and Z parts.",
            &["xyz", "components of vector", "get x", "break apart vector"],
            vec![PortSpec::new("vector", Vector, "The vector")],
            vec![
                PortSpec::new("x", Number, "X part"),
                PortSpec::new("y", Number, "Y part"),
                PortSpec::new("z", Number, "Z part"),
            ],
        ),
        |args| {
            let v = vector(&args[0])?;
            Ok(vec![
                vec![Value::Number(v.x)],
                vec![Value::Number(v.y)],
                vec![Value::Number(v.z)],
            ])
        },
    );

    add(
        c,
        spec(
            "vector_between",
            "Vector Between",
            "vectors",
            "The vector that leads from one point to another (end minus start).",
            &[
                "direction between points",
                "from to",
                "displacement",
                "offset between",
                "difference of points",
            ],
            vec![
                PortSpec::new("from", Point, "Start point"),
                PortSpec::new("to", Point, "End point"),
            ],
            vec![PortSpec::new(
                "vector",
                Vector,
                "Vector from 'from' to 'to'",
            )],
        ),
        |args| {
            let (a, b) = (point(&args[0])?, point(&args[1])?);
            Ok(vec![vec![Value::Vector(Point3::new(
                b.x - a.x,
                b.y - a.y,
                b.z - a.z,
            ))]])
        },
    );

    add(
        c,
        spec(
            "vector_add",
            "Vector Add",
            "vectors",
            "Adds two vectors.",
            &["sum of vectors", "combine vectors", "plus", "resultant"],
            vec![
                PortSpec::new("a", Vector, "First vector").with_default(zero()),
                PortSpec::new("b", Vector, "Second vector").with_default(zero()),
            ],
            vec![PortSpec::new("vector", Vector, "a + b")],
        ),
        |args| {
            let (a, b) = (vector(&args[0])?, vector(&args[1])?);
            Ok(vec![vec![Value::Vector(Point3::new(
                a.x + b.x,
                a.y + b.y,
                a.z + b.z,
            ))]])
        },
    );

    add(
        c,
        spec(
            "vector_scale",
            "Vector Scale",
            "vectors",
            "Multiplies a vector by a number: it keeps its direction and its size changes. A negative factor reverses it.",
            &[
                "amplitude",
                "stretch vector",
                "multiply vector",
                "resize vector",
                "reverse vector",
            ],
            vec![
                PortSpec::new("vector", Vector, "The vector").with_default(zero()),
                PortSpec::new("factor", Number, "The number to multiply by")
                    .with_default(Value::Number(1.0)),
            ],
            vec![PortSpec::new("vector", Vector, "The scaled vector")],
        ),
        |args| {
            let (v, f) = (vector(&args[0])?, num(&args[1])?);
            Ok(vec![vec![Value::Vector(Point3::new(
                v.x * f,
                v.y * f,
                v.z * f,
            ))]])
        },
    );

    add(
        c,
        spec(
            "vector_length",
            "Vector Length",
            "vectors",
            "The size (magnitude) of a vector.",
            &["magnitude", "norm", "how long is vector", "size of vector"],
            vec![PortSpec::new("vector", Vector, "The vector").with_default(zero())],
            vec![PortSpec::new("length", Number, "The length")],
        ),
        |args| Ok(vec![vec![Value::Number(len(&vector(&args[0])?))]]),
    );

    add(
        c,
        spec(
            "vector_angle",
            "Vector Angle",
            "vectors",
            "The angle between two vectors in radians, from 0 (same direction) to pi (opposite). Fails if either vector is the zero vector, which has no direction.",
            &[
                "angle between",
                "between two vectors",
                "how far apart in direction",
                "alignment",
            ],
            vec![
                PortSpec::new("a", Vector, "The first vector (not zero)"),
                PortSpec::new("b", Vector, "The second vector (not zero)"),
            ],
            vec![PortSpec::new("angle", Number, "The angle in radians")],
        ),
        |args| {
            let (a, b) = (vector(&args[0])?, vector(&args[1])?);
            let (la, lb) = (len(&a), len(&b));
            if la == 0.0 || lb == 0.0 {
                return Err(
                    "the zero vector has no direction, so it has no angle to another vector".into(),
                );
            }
            let cos = ((a.x * b.x + a.y * b.y + a.z * b.z) / (la * lb)).clamp(-1.0, 1.0);
            Ok(vec![vec![Value::Number(cos.acos())]])
        },
    );

    add(
        c,
        spec(
            "unit_vector",
            "Unit Vector",
            "vectors",
            "Scales a vector to length 1, keeping its direction. Fails for the zero vector, which has no direction.",
            &["normalize", "normalise", "direction only", "length one"],
            vec![PortSpec::new("vector", Vector, "The vector (not zero)")],
            vec![PortSpec::new("vector", Vector, "The vector with length 1")],
        ),
        |args| {
            let v = vector(&args[0])?;
            let l = len(&v);
            if l == 0.0 {
                return Err("the zero vector has no direction".into());
            }
            Ok(vec![vec![Value::Vector(Point3::new(
                v.x / l,
                v.y / l,
                v.z / l,
            ))]])
        },
    );

    add(
        c,
        spec(
            "dot_product",
            "Dot Product",
            "vectors",
            "The dot product of two vectors: zero when they are at right angles, positive when they point roughly the same way, negative when roughly opposite.",
            &[
                "scalar product",
                "inner product",
                "angle test",
                "projection",
                "perpendicular test",
            ],
            vec![
                PortSpec::new("a", Vector, "First vector").with_default(zero()),
                PortSpec::new("b", Vector, "Second vector").with_default(zero()),
            ],
            vec![PortSpec::new("result", Number, "a . b")],
        ),
        |args| {
            let (a, b) = (vector(&args[0])?, vector(&args[1])?);
            Ok(vec![vec![Value::Number(a.x * b.x + a.y * b.y + a.z * b.z)]])
        },
    );

    add(
        c,
        spec(
            "cross_product",
            "Cross Product",
            "vectors",
            "A vector at right angles to both inputs, by the right-hand rule. Its length is the area of the parallelogram they span; it is zero when they are parallel.",
            &[
                "normal",
                "perpendicular vector",
                "surface normal",
                "vector product",
                "right hand rule",
            ],
            vec![
                PortSpec::new("a", Vector, "First vector").with_default(zero()),
                PortSpec::new("b", Vector, "Second vector").with_default(zero()),
            ],
            vec![PortSpec::new("vector", Vector, "a x b")],
        ),
        |args| {
            let (a, b) = (vector(&args[0])?, vector(&args[1])?);
            Ok(vec![vec![Value::Vector(Point3::new(
                a.y * b.z - a.z * b.y,
                a.z * b.x - a.x * b.z,
                a.x * b.y - a.y * b.x,
            ))]])
        },
    );

    add(
        c,
        spec(
            "move_by_vector",
            "Move By Vector",
            "vectors",
            "Moves a point along a vector. Use it with vector_scale to move a set distance in a direction.",
            &[
                "translate",
                "offset point",
                "push point",
                "shift point along direction",
                "displace",
            ],
            vec![
                PortSpec::new("point", Point, "The point to move"),
                PortSpec::new("vector", Vector, "How far and which way").with_default(zero()),
            ],
            vec![PortSpec::new("point", Point, "The moved point")],
        ),
        |args| {
            let (p, v) = (point(&args[0])?, vector(&args[1])?);
            Ok(vec![vec![Value::Point(Point3::new(
                p.x + v.x,
                p.y + v.y,
                p.z + v.z,
            ))]])
        },
    );
}
