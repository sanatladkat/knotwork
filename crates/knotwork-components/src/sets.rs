use crate::{add, num, spec};
use knotwork_core::{Catalog, PortSpec, Value, ValueType::Number};

pub fn register(c: &mut Catalog) {
    add(
        c,
        spec(
            "number",
            "Number",
            "params",
            "Holds a number. Use it as a named parameter that feeds other components.",
            &["constant", "slider", "parameter", "value", "input"],
            vec![PortSpec::new("value", Number, "The number").with_default(Value::Number(0.0))],
            vec![PortSpec::new("value", Number, "The same number")],
        ),
        |args| Ok(vec![vec![args[0].clone()]]),
    );

    add(
        c,
        spec(
            "series",
            "Series",
            "sets",
            "Makes a list of numbers that start at a value and grow by a fixed step.",
            &[
                "sequence",
                "list of numbers",
                "arithmetic progression",
                "count",
                "steps",
                "repeat",
                "increment",
            ],
            vec![
                PortSpec::new("start", Number, "First number").with_default(Value::Number(0.0)),
                PortSpec::new("step", Number, "Difference between neighbours")
                    .with_default(Value::Number(1.0)),
                PortSpec::new("count", Number, "How many numbers (whole, 0 or more)")
                    .with_default(Value::Number(10.0)),
            ],
            vec![PortSpec::new("series", Number, "The numbers")],
        ),
        |args| {
            let (start, step, count) = (num(&args[0])?, num(&args[1])?, num(&args[2])?);
            if count < 0.0 || count.fract() != 0.0 || count > 1_000_000.0 {
                return Err(
                    format!("count must be a whole number from 0 to 1000000, got {count}").into(),
                );
            }
            if !(start.is_finite() && step.is_finite() && (start + step * count).is_finite()) {
                return Err("start and step must be finite numbers that do not overflow".into());
            }
            let items = (0..count as usize)
                .map(|i| Value::Number(start + step * i as f64))
                .collect();
            Ok(vec![items])
        },
    );

    add(
        c,
        spec(
            "range",
            "Range",
            "sets",
            "Divides the span between two numbers into equal steps and returns every division, ends included.",
            &[
                "divide domain",
                "divide evenly",
                "linspace",
                "evenly spaced",
                "interpolate",
                "split interval",
                "subdivide",
            ],
            vec![
                PortSpec::new("from", Number, "Start of the span").with_default(Value::Number(0.0)),
                PortSpec::new("to", Number, "End of the span").with_default(Value::Number(1.0)),
                PortSpec::new("steps", Number, "Number of equal steps (whole, 1 or more)")
                    .with_default(Value::Number(10.0)),
            ],
            vec![PortSpec::new(
                "values",
                Number,
                "steps + 1 numbers from 'from' to 'to'",
            )],
        ),
        |args| {
            let (from, to, steps) = (num(&args[0])?, num(&args[1])?, num(&args[2])?);
            if steps < 1.0 || steps.fract() != 0.0 || steps > 1_000_000.0 {
                return Err(
                    format!("steps must be a whole number from 1 to 1000000, got {steps}").into(),
                );
            }
            let n = steps as usize;
            let items = (0..=n)
                .map(|i| Value::Number(from + (to - from) * i as f64 / n as f64))
                .collect();
            Ok(vec![items])
        },
    );
}
