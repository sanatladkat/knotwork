//! Data trees: values grouped into branches addressed by a path, like Grasshopper's.

use crate::value::Value;
use std::collections::BTreeMap;
use std::fmt;

/// The address of a branch, for example `{0;2}`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Path(pub Vec<usize>);

impl Path {
    /// The default path `{0}`.
    pub fn root() -> Self {
        Path(vec![0])
    }
}

impl fmt::Display for Path {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let parts: Vec<String> = self.0.iter().map(|i| i.to_string()).collect();
        write!(f, "{{{}}}", parts.join(";"))
    }
}

/// A set of branches. A single value is a tree with one branch holding one item.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tree {
    branches: BTreeMap<Path, Vec<Value>>,
}

impl Tree {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_item(v: Value) -> Self {
        Self::from_list(vec![v])
    }

    pub fn from_list(vs: Vec<Value>) -> Self {
        let mut t = Self::new();
        t.branches.insert(Path::root(), vs);
        t
    }

    /// Add values to a branch, creating the branch (even when `vs` is empty).
    pub fn extend(&mut self, path: &Path, vs: impl IntoIterator<Item = Value>) {
        self.branches.entry(path.clone()).or_default().extend(vs);
    }

    pub fn branches(&self) -> &BTreeMap<Path, Vec<Value>> {
        &self.branches
    }

    pub fn branch_count(&self) -> usize {
        self.branches.len()
    }

    pub fn item_count(&self) -> usize {
        self.branches.values().map(Vec::len).sum()
    }

    pub fn to_json(&self) -> serde_json::Value {
        let mut m = serde_json::Map::new();
        for (p, vs) in &self.branches {
            m.insert(
                p.to_string(),
                serde_json::Value::Array(vs.iter().map(Value::to_json).collect()),
            );
        }
        serde_json::Value::Object(m)
    }
}
