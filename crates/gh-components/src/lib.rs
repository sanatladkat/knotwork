//! The standard component set.
//!
//! Every component here declares its inputs, outputs, types and the words people use
//! for the task. The test suite checks that each one really produces what it declares.

mod geometry;
mod math;
mod sets;

use gh_core::{
    Catalog, ComponentError, ComponentSpec, ComputeResult, FnComponent, Point3, PortSpec, Value,
};

/// A catalog with every standard component registered.
pub fn standard_catalog() -> Catalog {
    let mut c = Catalog::new();
    for add in [math::register, sets::register, geometry::register] {
        add(&mut c);
    }
    c
}

// ---- helpers shared by the component modules ----

pub(crate) fn spec(
    id: &str,
    name: &str,
    category: &str,
    description: &str,
    keywords: &[&str],
    inputs: Vec<PortSpec>,
    outputs: Vec<PortSpec>,
) -> ComponentSpec {
    ComponentSpec {
        id: id.to_string(),
        name: name.to_string(),
        category: category.to_string(),
        description: description.to_string(),
        keywords: keywords.iter().map(|k| k.to_string()).collect(),
        inputs,
        outputs,
    }
}

pub(crate) fn add<F>(c: &mut Catalog, s: ComponentSpec, f: F)
where
    F: Fn(&[Value]) -> ComputeResult + Send + Sync + 'static,
{
    let id = s.id.clone();
    c.register(FnComponent::new(s, f))
        .unwrap_or_else(|e| panic!("duplicate standard component {id}: {e}"));
}

pub(crate) fn num(v: &Value) -> Result<f64, ComponentError> {
    match v {
        Value::Number(n) => Ok(*n),
        other => Err(format!("expected a number, got {}", other.ty()).into()),
    }
}

pub(crate) fn point(v: &Value) -> Result<Point3, ComponentError> {
    match v {
        Value::Point(p) => Ok(*p),
        other => Err(format!("expected a point, got {}", other.ty()).into()),
    }
}
