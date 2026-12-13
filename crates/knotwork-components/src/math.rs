use crate::{add, num, spec};
use knotwork_core::{Catalog, ComponentError, PortSpec, Value, ValueType::Number};

fn finite(r: f64) -> Result<f64, ComponentError> {
    if r.is_finite() {
        Ok(r)
    } else {
        Err("the result is not a finite number".into())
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
        &["smallest", "lowest", "min", "clamp upper"],
        0.0,
        |a, b| Ok(a.min(b)),
    );
    binary(
        c,
        "maximum",
        "Maximum",
        "The larger of two numbers.",
        &["largest", "highest", "max", "clamp lower"],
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
}
