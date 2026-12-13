//! The graph file format.
//!
//! ```json
//! {
//!   "nodes": [
//!     { "id": "a", "component": "number", "inputs": { "value": 4 } },
//!     { "id": "sum", "component": "add", "inputs": { "b": 1 } }
//!   ],
//!   "wires": [ { "from": "a.value", "to": "sum.a" } ]
//! }
//! ```

use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Deserialize)]
pub struct GraphFile {
    pub nodes: Vec<NodeDef>,
    #[serde(default)]
    pub wires: Vec<WireDef>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NodeDef {
    pub id: String,
    pub component: String,
    /// Literal values for inputs that are not wired.
    #[serde(default)]
    pub inputs: BTreeMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WireDef {
    /// `node.output`
    pub from: String,
    /// `node.input`
    pub to: String,
}

impl GraphFile {
    pub fn from_json_str(s: &str) -> Result<Self, String> {
        serde_json::from_str(s).map_err(|e| format!("invalid graph file: {e}"))
    }
}
