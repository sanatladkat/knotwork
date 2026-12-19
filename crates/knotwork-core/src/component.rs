//! Components: the nodes you can place in a graph, and how they describe themselves.

use crate::tree::Tree;
use crate::value::{Value, ValueType};
use std::fmt;

/// How an input receives its data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// One item at a time. The component runs once per matched item.
    Item,
    /// The whole list of a branch at once.
    List,
}

impl fmt::Display for Access {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Access::Item => "item",
            Access::List => "list",
        })
    }
}

/// One input or output of a component.
#[derive(Debug, Clone)]
pub struct PortSpec {
    pub name: String,
    pub ty: ValueType,
    pub description: String,
    /// Used when the input is neither wired nor given a literal.
    pub default: Option<Value>,
    /// Only meaningful for inputs.
    pub access: Access,
}

impl PortSpec {
    pub fn new(name: &str, ty: ValueType, description: &str) -> Self {
        Self {
            name: name.to_string(),
            ty,
            description: description.to_string(),
            default: None,
            access: Access::Item,
        }
    }

    pub fn with_default(mut self, v: Value) -> Self {
        self.default = Some(v);
        self
    }

    /// Make this input receive the whole list of a branch.
    pub fn as_list(mut self) -> Self {
        self.access = Access::List;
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
    /// True for components that read whole trees and decide their own output branches
    /// (graft, flatten, partition, flip, tree branch, clean tree). They bypass list matching.
    pub restructures: bool,
}

impl ComponentSpec {
    pub fn input_index(&self, name: &str) -> Option<usize> {
        self.inputs.iter().position(|p| p.name == name)
    }

    pub fn output_index(&self, name: &str) -> Option<usize> {
        self.outputs.iter().position(|p| p.name == name)
    }

    /// True if any port is generic (`any`). All generic ports of a component share one
    /// concrete type, which is worked out per node from its wires and literals.
    pub fn is_generic(&self) -> bool {
        self.inputs
            .iter()
            .chain(&self.outputs)
            .any(|p| p.ty == ValueType::Any)
    }

    /// True if any input takes a whole list. Such a component runs once per branch
    /// instead of once per item.
    pub fn is_branch(&self) -> bool {
        self.inputs.iter().any(|p| p.access == Access::List)
    }

    /// A one-line plain-language description of how the component treats lists and trees.
    pub fn tree_behavior(&self) -> String {
        if self.restructures {
            "Works on the whole tree: reads every branch and builds new branches. The description says how."
                .to_string()
        } else if self.is_branch() {
            let lists: Vec<&str> = self
                .inputs
                .iter()
                .filter(|p| p.access == Access::List)
                .map(|p| p.name.as_str())
                .collect();
            let singles: Vec<&str> = self
                .inputs
                .iter()
                .filter(|p| p.access == Access::Item)
                .map(|p| p.name.as_str())
                .collect();
            let mut s = format!(
                "Runs once per branch. Receives the whole list in: {}.",
                lists.join(", ")
            );
            if !singles.is_empty() {
                s.push_str(&format!(
                    " Each branch must hold exactly one item for: {}.",
                    singles.join(", ")
                ));
            }
            s.push_str(" Outputs stay on the same branch path.");
            s
        } else {
            "Runs once per item. Lists are matched by the longest one (shorter lists repeat their last item). Outputs stay on the same branch path.".to_string()
        }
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

    /// Item mode: compute one set of matched input items. The engine handles trees
    /// and list matching.
    fn compute(&self, args: &[Value]) -> ComputeResult;

    /// Branch mode, used when the spec has a list input: one slice per input, in input
    /// order. List inputs get the whole branch; item inputs get exactly one item.
    fn compute_branch(&self, _args: &[&[Value]]) -> ComputeResult {
        Err("this component works item by item".into())
    }

    /// Tree mode, used when the spec says it restructures: the whole input trees in, the
    /// whole output trees out, one per output port.
    fn compute_tree(&self, _inputs: &[Tree]) -> Result<Vec<Tree>, ComponentError> {
        Err("this component does not restructure trees".into())
    }
}

/// A tree-restructuring component built from a closure.
pub struct TreeFnComponent<F> {
    spec: ComponentSpec,
    f: F,
}

impl<F> TreeFnComponent<F>
where
    F: Fn(&[Tree]) -> Result<Vec<Tree>, ComponentError> + Send + Sync + 'static,
{
    pub fn new(spec: ComponentSpec, f: F) -> Self {
        assert!(
            spec.restructures,
            "{} is not marked as restructuring",
            spec.id
        );
        Self { spec, f }
    }
}

impl<F> Component for TreeFnComponent<F>
where
    F: Fn(&[Tree]) -> Result<Vec<Tree>, ComponentError> + Send + Sync + 'static,
{
    fn spec(&self) -> &ComponentSpec {
        &self.spec
    }

    fn compute(&self, _args: &[Value]) -> ComputeResult {
        Err("this component works on whole trees".into())
    }

    fn compute_tree(&self, inputs: &[Tree]) -> Result<Vec<Tree>, ComponentError> {
        (self.f)(inputs)
    }
}

/// An item-mode component built from a closure.
pub struct FnComponent<F> {
    spec: ComponentSpec,
    f: F,
}

impl<F> FnComponent<F>
where
    F: Fn(&[Value]) -> ComputeResult + Send + Sync + 'static,
{
    pub fn new(spec: ComponentSpec, f: F) -> Self {
        assert!(
            !spec.is_branch(),
            "{} has a list input; use BranchFnComponent",
            spec.id
        );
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

/// A branch-mode component built from a closure.
pub struct BranchFnComponent<F> {
    spec: ComponentSpec,
    f: F,
}

impl<F> BranchFnComponent<F>
where
    F: Fn(&[&[Value]]) -> ComputeResult + Send + Sync + 'static,
{
    pub fn new(spec: ComponentSpec, f: F) -> Self {
        assert!(
            spec.is_branch(),
            "{} has no list input; use FnComponent",
            spec.id
        );
        Self { spec, f }
    }
}

impl<F> Component for BranchFnComponent<F>
where
    F: Fn(&[&[Value]]) -> ComputeResult + Send + Sync + 'static,
{
    fn spec(&self) -> &ComponentSpec {
        &self.spec
    }

    fn compute(&self, _args: &[Value]) -> ComputeResult {
        Err("this component works on whole lists".into())
    }

    fn compute_branch(&self, args: &[&[Value]]) -> ComputeResult {
        (self.f)(args)
    }
}
