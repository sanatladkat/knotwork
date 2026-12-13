//! True/false logic, comparisons and choosing between values.

use crate::{add, boolean, num, spec};
use knotwork_core::{
    Catalog, PortSpec, Value,
    ValueType::{Any, Bool, Number},
};

fn compare(
    c: &mut Catalog,
    id: &str,
    name: &str,
    description: &str,
    keywords: &[&str],
    f: fn(f64, f64) -> bool,
) {
    add(
        c,
        spec(
            id,
            name,
            "logic",
            description,
            keywords,
            vec![
                PortSpec::new("a", Number, "First number").with_default(Value::Number(0.0)),
                PortSpec::new("b", Number, "Second number").with_default(Value::Number(0.0)),
            ],
            vec![PortSpec::new("result", Bool, "true or false")],
        ),
        move |args| Ok(vec![vec![Value::Bool(f(num(&args[0])?, num(&args[1])?))]]),
    );
}

pub fn register(c: &mut Catalog) {
    compare(
        c,
        "larger_than",
        "Larger Than",
        "True when the first number is strictly larger than the second.",
        &["greater than", "bigger", "more than", "compare", "above"],
        |a, b| a > b,
    );
    compare(
        c,
        "smaller_than",
        "Smaller Than",
        "True when the first number is strictly smaller than the second.",
        &["less than", "lower", "fewer than", "compare", "below"],
        |a, b| a < b,
    );

    add(
        c,
        spec(
            "equals",
            "Equals",
            "logic",
            "True when two values of the same type are exactly equal. Numbers are compared exactly, so 0.1 + 0.2 does not equal 0.3.",
            &["same", "identical", "match", "compare", "is equal"],
            vec![
                PortSpec::new("a", Any, "First value"),
                PortSpec::new("b", Any, "Second value"),
            ],
            vec![PortSpec::new("result", Bool, "true or false")],
        ),
        |args| Ok(vec![vec![Value::Bool(args[0] == args[1])]]),
    );

    add(
        c,
        spec(
            "and",
            "And",
            "logic",
            "True only when both inputs are true.",
            &["both", "all of", "boolean", "conjunction"],
            vec![
                PortSpec::new("a", Bool, "First value").with_default(Value::Bool(true)),
                PortSpec::new("b", Bool, "Second value").with_default(Value::Bool(true)),
            ],
            vec![PortSpec::new("result", Bool, "true or false")],
        ),
        |args| {
            Ok(vec![vec![Value::Bool(
                boolean(&args[0])? && boolean(&args[1])?,
            )]])
        },
    );

    add(
        c,
        spec(
            "or",
            "Or",
            "logic",
            "True when at least one input is true.",
            &["either", "any of", "boolean", "disjunction"],
            vec![
                PortSpec::new("a", Bool, "First value").with_default(Value::Bool(false)),
                PortSpec::new("b", Bool, "Second value").with_default(Value::Bool(false)),
            ],
            vec![PortSpec::new("result", Bool, "true or false")],
        ),
        |args| {
            Ok(vec![vec![Value::Bool(
                boolean(&args[0])? || boolean(&args[1])?,
            )]])
        },
    );

    add(
        c,
        spec(
            "not",
            "Not",
            "logic",
            "Flips true to false and false to true.",
            &["invert", "opposite", "negation", "boolean", "flip"],
            vec![PortSpec::new("a", Bool, "The value to flip").with_default(Value::Bool(false))],
            vec![PortSpec::new("result", Bool, "The opposite value")],
        ),
        |args| Ok(vec![vec![Value::Bool(!boolean(&args[0])?)]]),
    );

    add(
        c,
        spec(
            "if",
            "If",
            "logic",
            "Chooses between two values of the same type: the first when the condition is true, the second when it is false. Both values are always computed.",
            &[
                "choose",
                "select",
                "conditional",
                "either or",
                "switch",
                "ternary",
            ],
            vec![
                PortSpec::new(
                    "condition",
                    Bool,
                    "true picks 'when_true', false picks 'when_false'",
                ),
                PortSpec::new("when_true", Any, "Value used when the condition is true"),
                PortSpec::new("when_false", Any, "Value used when the condition is false"),
            ],
            vec![PortSpec::new("result", Any, "The chosen value")],
        ),
        |args| {
            let pick = if boolean(&args[0])? {
                &args[1]
            } else {
                &args[2]
            };
            Ok(vec![vec![pick.clone()]])
        },
    );
}
