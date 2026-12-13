//! JSON renderings of components and results, shared by the command line and the
//! agent server so they always agree.

use crate::{Catalog, ComponentSpec, Evaluation, GraphFile, PortSpec};
use serde_json::{Map, Value as Json, json};

pub fn port_to_json(p: &PortSpec) -> Json {
    json!({
        "name": p.name,
        "type": p.ty.name(),
        "description": p.description,
        "default": p.default.as_ref().map(|d| d.to_json()),
        "access": p.access.to_string(),
    })
}

pub fn spec_to_json(s: &ComponentSpec) -> Json {
    json!({
        "id": s.id,
        "name": s.name,
        "category": s.category,
        "description": s.description,
        "keywords": s.keywords,
        "mode": if s.is_branch() { "branch" } else { "item" },
        "generic": s.is_generic(),
        "tree_behavior": s.tree_behavior(),
        "inputs": s.inputs.iter().map(port_to_json).collect::<Vec<_>>(),
        "outputs": s.outputs.iter().map(port_to_json).collect::<Vec<_>>(),
    })
}

/// The nodes to show: only the final ones (nothing wired after them), or all of them.
pub fn shown_nodes(ev: &Evaluation, all: bool) -> Vec<&String> {
    if all {
        ev.order.iter().collect()
    } else {
        ev.order.iter().filter(|id| ev.sinks.contains(id)).collect()
    }
}

/// The results of a run as JSON, and notes about anything that was cut short.
pub struct RunJson {
    /// `{ node id: { output port: { "{path}": [items...] } } }`
    pub nodes: Json,
    pub notes: Vec<String>,
}

/// Render the outputs of the shown nodes. A branch with more than `max_items` items
/// is cut to its first `max_items`, and a note says how many there were.
pub fn run_to_json(
    graph: &GraphFile,
    catalog: &Catalog,
    ev: &Evaluation,
    all: bool,
    max_items: usize,
) -> RunJson {
    let mut nodes = Map::new();
    let mut notes = Vec::new();
    for id in shown_nodes(ev, all) {
        let node = graph
            .nodes
            .iter()
            .find(|n| &n.id == id)
            .expect("evaluated nodes come from the graph");
        let spec = catalog
            .get(&node.component)
            .expect("validated before running")
            .spec();
        let mut ports = Map::new();
        for (p, tree) in spec.outputs.iter().zip(&ev.outputs[id.as_str()]) {
            let mut branches = Map::new();
            for (path, vals) in tree.branches() {
                let shown = vals.len().min(max_items);
                if vals.len() > shown {
                    notes.push(format!(
                        "{id}.{} {path}: showing the first {shown} of {} items",
                        p.name,
                        vals.len()
                    ));
                }
                branches.insert(
                    path.to_string(),
                    Json::Array(vals.iter().take(shown).map(|v| v.to_json()).collect()),
                );
            }
            ports.insert(p.name.clone(), Json::Object(branches));
        }
        nodes.insert(id.clone(), Json::Object(ports));
    }
    RunJson {
        nodes: Json::Object(nodes),
        notes,
    }
}

fn port_text(p: &PortSpec) -> String {
    let mut t = format!("{}: {}", p.name, p.ty.name());
    if p.access.to_string() != "item" {
        t += &format!(" [{}]", p.access);
    }
    if let Some(d) = &p.default {
        t += &format!(" = {}", d.to_json());
    }
    t
}

/// A short plain-text description of a component, written for a reader that pays per word:
/// one line for what it does, one for inputs (with defaults), one for outputs, one for how
/// it treats lists. It carries the same facts an agent needs as the full JSON, in a fraction
/// of the space.
pub fn spec_to_text(s: &ComponentSpec) -> String {
    format!(
        "{} ({}): {}\n in: {}\n out: {}\n lists: {}",
        s.id,
        s.category,
        s.description,
        s.inputs
            .iter()
            .map(port_text)
            .collect::<Vec<_>>()
            .join(", "),
        s.outputs
            .iter()
            .map(port_text)
            .collect::<Vec<_>>()
            .join(", "),
        s.tree_behavior(),
    )
}
