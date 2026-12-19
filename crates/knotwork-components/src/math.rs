use crate::{add, num, spec};
use knotwork_core::{Catalog, ComponentError, PortSpec, Value, ValueType::Number};

fn finite(r: f64) -> Result<f64, ComponentError> {
    if r.is_finite() {
        Ok(r)
    } else {
        Err("the result is not a finite number (the values are too large, or a root of a negative number was taken)".into())
    }
}

fn binary(
    c: &mut Catalog,
    id: &str,
    name: &str,
    description: &str,
    keywords: &[&str],
    default_b: f64,
    f: fn(f64, f64) -> Result<f64, ComponentError>,
) {
    add(
        c,
        spec(
            id,
            name,
            "math",
            description,
            keywords,
            vec![
                PortSpec::new("a", Number, "First number").with_default(Value::Number(0.0)),
                PortSpec::new("b", Number, "Second number").with_default(Value::Number(default_b)),
            ],
            vec![PortSpec::new("result", Number, "The result")],
        ),
        move |args| {
            let r = finite(f(num(&args[0])?, num(&args[1])?)?)?;
            Ok(vec![vec![Value::Number(r)]])
        },
    );
}

fn unary(
    c: &mut Catalog,
    id: &str,
    name: &str,
    description: &str,
    keywords: &[&str],
    f: fn(f64) -> f64,
) {
    add(
        c,
        spec(
            id,
            name,
            "math",
            description,
            keywords,
            vec![PortSpec::new("a", Number, "The number").with_default(Value::Number(0.0))],
            vec![PortSpec::new("result", Number, "The result")],
        ),
        move |args| Ok(vec![vec![Value::Number(finite(f(num(&args[0])?))?)]]),
    );
}

pub fn register(c: &mut Catalog) {
    binary(
        c,
        "add",
        "Addition",
        "Adds two numbers.",
        &["sum", "plus", "total"],
        0.0,
        |a, b| Ok(a + b),
    );
    binary(
        c,
        "subtract",
        "Subtraction",
        "Subtracts the second number from the first.",
        &["minus", "difference", "take away"],
        0.0,
        |a, b| Ok(a - b),
    );
    binary(
        c,
        "multiply",
        "Multiplication",
        "Multiplies two numbers.",
        &["times", "product", "scale", "factor"],
        1.0,
        |a, b| Ok(a * b),
    );
    binary(
        c,
        "divide",
        "Division",
        "Divides the first number by the second. Fails if the second is zero.",
        &["quotient", "ratio", "split"],
        1.0,
        |a, b| {
            if b == 0.0 {
                Err("division by zero".into())
            } else {
                Ok(a / b)
            }
        },
    );
    binary(
        c,
        "power",
        "Power",
        "Raises the first number to the power of the second. Fails if the result is not a finite number.",
        &["exponent", "square", "cube", "raise to", "exponentiation"],
        1.0,
        |a, b| Ok(a.powf(b)),
    );
    binary(
        c,
        "modulo",
        "Modulo",
        "Remainder after dividing the first number by the second. The result has the sign of the second number. Fails if the second is zero.",
        &["remainder", "mod", "wrap around", "cycle", "repeat pattern"],
        1.0,
        |a, b| {
            if b == 0.0 {
                Err("modulo by zero".into())
            } else {
                Ok(a - b * (a / b).floor())
            }
        },
    );
    binary(
        c,
        "minimum",
        "Minimum",
        "The smaller of two numbers.",
        &["smallest", "lowest", "min", "lesser of two"],
        0.0,
        |a, b| Ok(a.min(b)),
    );
    binary(
        c,
        "maximum",
        "Maximum",
        "The larger of two numbers.",
        &["largest", "highest", "max", "greater of two"],
        0.0,
        |a, b| Ok(a.max(b)),
    );
    unary(
        c,
        "negate",
        "Negate",
        "Flips the sign of a number.",
        &["invert sign", "opposite", "minus"],
        |a| -a,
    );
    unary(
        c,
        "absolute",
        "Absolute",
        "The size of a number without its sign.",
        &["abs", "magnitude", "positive", "remove sign"],
        f64::abs,
    );
    unary(
        c,
        "sine",
        "Sine",
        "The sine of an angle given in radians.",
        &["sin", "trigonometry", "wave", "oscillate"],
        f64::sin,
    );
    unary(
        c,
        "cosine",
        "Cosine",
        "The cosine of an angle given in radians.",
        &["cos", "trigonometry", "wave", "oscillate"],
        f64::cos,
    );
    unary(
        c,
        "radians",
        "Radians",
        "Converts an angle from degrees to radians, which is what rotate_point, sine and cosine expect.",
        &["degrees to radians", "convert angle", "deg", "angle units"],
        f64::to_radians,
    );

    add(
        c,
        spec(
            "remap",
            "Remap",
            "math",
            "Maps a number from one range onto another, for example distances to panel sizes. Values outside the source range are extended in the same proportion; use clamp to stop that.",
            &[
                "remap numbers",
                "map range",
                "rescale",
                "normalize",
                "scale values",
                "domain",
                "interpolate between ranges",
            ],
            vec![
                PortSpec::new("value", Number, "The number to map")
                    .with_default(Value::Number(0.0)),
                PortSpec::new("from_min", Number, "Start of the source range")
                    .with_default(Value::Number(0.0)),
                PortSpec::new(
                    "from_max",
                    Number,
                    "End of the source range (not equal to from_min)",
                )
                .with_default(Value::Number(1.0)),
                PortSpec::new("to_min", Number, "Start of the target range")
                    .with_default(Value::Number(0.0)),
                PortSpec::new("to_max", Number, "End of the target range")
                    .with_default(Value::Number(1.0)),
            ],
            vec![PortSpec::new("result", Number, "The mapped number")],
        ),
        |args| {
            let (v, a, b, c2, d) = (
                num(&args[0])?,
                num(&args[1])?,
                num(&args[2])?,
                num(&args[3])?,
                num(&args[4])?,
            );
            if a == b {
                return Err("from_min and from_max must be different".into());
            }
            let r = finite(c2 + (v - a) / (b - a) * (d - c2))?;
            Ok(vec![vec![Value::Number(r)]])
        },
    );

    add(
        c,
        spec(
            "clamp",
            "Clamp",
            "math",
            "Keeps a number between a lowest and a highest value.",
            &[
                "limit",
                "restrict",
                "bound",
                "constrain",
                "saturate",
                "min max",
            ],
            vec![
                PortSpec::new("value", Number, "The number to limit")
                    .with_default(Value::Number(0.0)),
                PortSpec::new("min", Number, "Lowest allowed value")
                    .with_default(Value::Number(0.0)),
                PortSpec::new("max", Number, "Highest allowed value (not below min)")
                    .with_default(Value::Number(1.0)),
            ],
            vec![PortSpec::new("result", Number, "The limited number")],
        ),
        |args| {
            let (v, lo, hi) = (num(&args[0])?, num(&args[1])?, num(&args[2])?);
            if lo > hi {
                return Err(format!("min ({lo}) is larger than max ({hi})").into());
            }
            Ok(vec![vec![Value::Number(v.clamp(lo, hi))]])
        },
    );
}
