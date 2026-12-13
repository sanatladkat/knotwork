//! Components: the nodes you can place in a graph, and how they describe themselves.

use crate::value::{Value, ValueType};
use std::fmt;

/// One input or output of a component.
#[derive(Debug, Clone)]
pub struct PortSpec {
    pub name: String,
    pub ty: ValueType,
    pub description: String,
    /// Used when the input is neither wired nor given a literal.
    pub default: Option<Value>,
}

impl PortSpec {
    pub fn new(name: &str, ty: ValueType, description: &str) -> Self {
        Self {
            name: name.to_string(),
            ty,
            description: description.to_string(),
            default: None,
        }
    }

    pub fn with_default(mut self, v: Value) -> Self {
        self.default = Some(v);
        self
    }
}

/// Everything a user or an agent can learn about a component without running it.
#[derive(Debug, Clone)]
pub struct ComponentSpec {
    pub id: String,
    pub name: String,
    pub category: String,
    pub description: String,
    /// Words people use for this task, so searching "divide evenly" finds `range`.
    pub keywords: Vec<String>,
    pub inputs: Vec<PortSpec>,
    pub outputs: Vec<PortSpec>,
}

impl ComponentSpec {
    pub fn input_index(&self, name: &str) -> Option<usize> {
        self.inputs.iter().position(|p| p.name == name)
    }

    pub fn output_index(&self, name: &str) -> Option<usize> {
        self.outputs.iter().position(|p| p.name == name)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ComponentError(pub String);

impl fmt::Display for ComponentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ComponentError {}

impl From<&str> for ComponentError {
    fn from(s: &str) -> Self {
        ComponentError(s.to_string())
    }
}

impl From<String> for ComponentError {
    fn from(s: String) -> Self {
        ComponentError(s)
    }
}

/// One output per entry; each entry is the list of values produced for that output.
pub type ComputeResult = Result<Vec<Vec<Value>>, ComponentError>;

pub trait Component: Send + Sync {
    fn spec(&self) -> &ComponentSpec;

    /// Compute one set of matched input items. The engine handles trees and list matching.
    fn compute(&self, args: &[Value]) -> ComputeResult;
}

/// A component built from a closure.
pub struct FnComponent<F> {
    spec: ComponentSpec,
    f: F,
}

impl<F> FnComponent<F>
where
    F: Fn(&[Value]) -> ComputeResult + Send + Sync + 'static,
{
    pub fn new(spec: ComponentSpec, f: F) -> Self {
        Self { spec, f }
    }
}

impl<F> Component for FnComponent<F>
where
    F: Fn(&[Value]) -> ComputeResult + Send + Sync + 'static,
{
    fn spec(&self) -> &ComponentSpec {
        &self.spec
    }

    fn compute(&self, args: &[Value]) -> ComputeResult {
        (self.f)(args)
    }
}
