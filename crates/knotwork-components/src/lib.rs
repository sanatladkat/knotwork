//! The standard component set.
//!
//! Every component here declares its inputs, outputs, types and the words people use
//! for the task. The test suite checks that each one really produces what it declares.

mod curves;
mod fabrication;
mod geometry;
mod lists;
mod logic;
mod math;
mod packing;
mod polygons;
mod sets;
mod solids;
mod surfaces;
pub use solids::solid_mesh;
pub use surfaces::surface_mesh;
mod trees;
mod vectors;

use knotwork_core::{
    BranchFnComponent, Catalog, ComponentError, ComponentSpec, ComputeResult, FnComponent, Point3,
    PortSpec, Value,
};

/// A catalog with every standard component registered.
pub fn standard_catalog() -> Catalog {
    let mut c = Catalog::new();
    for add in [
        math::register,
        sets::register,
        lists::register,
        logic::register,
        geometry::register,
        vectors::register,
        polygons::register,
        packing::register,
        fabrication::register,
        trees::register,
        solids::register,
        curves::register,
        surfaces::register,
    ] {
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
        restructures: false,
    }
}

/// Register an item-mode component.
pub(crate) fn add<F>(c: &mut Catalog, s: ComponentSpec, f: F)
where
    F: Fn(&[Value]) -> ComputeResult + Send + Sync + 'static,
{
    let id = s.id.clone();
    c.register(FnComponent::new(s, f))
        .unwrap_or_else(|e| panic!("duplicate standard component {id}: {e}"));
}

/// Register a branch-mode component (one with a list input).
pub(crate) fn add_branch<F>(c: &mut Catalog, s: ComponentSpec, f: F)
where
    F: Fn(&[&[Value]]) -> ComputeResult + Send + Sync + 'static,
{
    let id = s.id.clone();
    c.register(BranchFnComponent::new(s, f))
        .unwrap_or_else(|e| panic!("duplicate standard component {id}: {e}"));
}

/// Register a component that reads whole trees and builds its own branches.
pub(crate) fn add_tree<F>(c: &mut Catalog, mut s: ComponentSpec, f: F)
where
    F: Fn(&[knotwork_core::Tree]) -> Result<Vec<knotwork_core::Tree>, ComponentError>
        + Send
        + Sync
        + 'static,
{
    s.restructures = true;
    let id = s.id.clone();
    c.register(knotwork_core::TreeFnComponent::new(s, f))
        .unwrap_or_else(|e| panic!("duplicate standard component {id}: {e}"));
}

pub(crate) fn num(v: &Value) -> Result<f64, ComponentError> {
    match v {
        Value::Number(n) => Ok(*n),
        other => Err(format!("expected a number, got {}", other.ty()).into()),
    }
}

pub(crate) fn boolean(v: &Value) -> Result<bool, ComponentError> {
    match v {
        Value::Bool(b) => Ok(*b),
        other => Err(format!("expected true or false, got {}", other.ty()).into()),
    }
}

pub(crate) fn point(v: &Value) -> Result<Point3, ComponentError> {
    match v {
        Value::Point(p) => Ok(*p),
        other => Err(format!("expected a point, got {}", other.ty()).into()),
    }
}

pub(crate) fn vector(v: &Value) -> Result<Point3, ComponentError> {
    match v {
        Value::Vector(p) => Ok(*p),
        other => Err(format!("expected a vector, got {}", other.ty()).into()),
    }
}

pub(crate) fn line_ends(v: &Value) -> Result<(Point3, Point3), ComponentError> {
    match v {
        Value::Line { start, end } => Ok((*start, *end)),
        other => Err(format!("expected a line, got {}", other.ty()).into()),
    }
}

pub(crate) fn numbers(list: &[Value]) -> Result<Vec<f64>, ComponentError> {
    list.iter().map(num).collect()
}

/// A whole number, checked so that fractions are rejected instead of silently rounded.
pub(crate) fn whole(n: f64, what: &str) -> Result<i64, ComponentError> {
    if n.fract() != 0.0 {
        return Err(format!("{what} must be a whole number, got {n}").into());
    }
    if n.abs() > 1e9 {
        return Err(format!("{what} is too large: the limit is 1000000000, got {n}").into());
    }
    Ok(n as i64)
}
