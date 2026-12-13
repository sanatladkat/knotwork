use crate::{add, num, spec};
use gh_core::{Catalog, ComponentError, PortSpec, Value, ValueType::Number};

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
            Ok(vec![vec![Value::Number(f(
                num(&args[0])?,
                num(&args[1])?,
            )?)]])
        },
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
}
