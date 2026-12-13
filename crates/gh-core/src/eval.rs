//! Validating and evaluating a graph.
//!
//! List matching ("longest list"): for one component, if every input has a single
//! branch, that branch is used for all of them. If some inputs have several
//! branches, the component runs once per branch path, and single-branch inputs
//! are reused for every path.
//!
//! Item components then match the lists within a branch by the longest one; shorter
//! lists repeat their last item. Branch components (those with a list input) run once
//! per branch path instead: list inputs get the whole branch, item inputs must hold
//! exactly one item.

use crate::catalog::Catalog;
use crate::component::{Access, Component, ComponentSpec};
use crate::graph::GraphFile;
use crate::tree::{Path, Tree};
use crate::value::{Value, ValueType};
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum EvalError {
    DuplicateNode(String),
    UnknownComponent {
        node: String,
        component: String,
        suggestions: Vec<String>,
    },
    BadWireEnd(String),
    UnknownNode {
        wire: String,
        node: String,
    },
    UnknownPort {
        node: String,
        port: String,
    },
    TypeMismatch {
        wire: String,
        from: ValueType,
        to: ValueType,
    },
    MultipleWires {
        node: String,
        port: String,
    },
    WireAndLiteral {
        node: String,
        port: String,
    },
    BadLiteral {
        node: String,
        port: String,
        reason: String,
    },
    MissingInput {
        node: String,
        port: String,
    },
    Cycle(Vec<String>),
    Component {
        node: String,
        message: String,
    },
}

impl fmt::Display for EvalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use EvalError::*;
        match self {
            DuplicateNode(n) => write!(f, "node id '{n}' is used more than once"),
            UnknownComponent {
                node,
                component,
                suggestions,
            } => {
                write!(
                    f,
                    "node '{node}' uses component '{component}', which does not exist in the catalog"
                )?;
                if !suggestions.is_empty() {
                    write!(f, ". Did you mean: {}?", suggestions.join(", "))?;
                }
                Ok(())
            }
            BadWireEnd(s) => write!(f, "'{s}' is not in the form 'node.port'"),
            UnknownNode { wire, node } => {
                write!(f, "wire '{wire}' refers to unknown node '{node}'")
            }
            UnknownPort { node, port } => write!(f, "node '{node}' has no port '{port}'"),
            TypeMismatch { wire, from, to } => {
                write!(f, "wire '{wire}' connects a {from} output to a {to} input")
            }
            MultipleWires { node, port } => {
                write!(f, "input '{node}.{port}' has more than one wire")
            }
            WireAndLiteral { node, port } => write!(
                f,
                "input '{node}.{port}' has both a wire and a literal value; use one"
            ),
            BadLiteral { node, port, reason } => {
                write!(f, "bad literal for '{node}.{port}': {reason}")
            }
            MissingInput { node, port } => write!(
                f,
                "input '{node}.{port}' has no wire, no literal and no default"
            ),
            Cycle(nodes) => write!(f, "the graph has a cycle involving: {}", nodes.join(", ")),
            Component { node, message } => write!(f, "node '{node}' failed: {message}"),
        }
    }
}

impl std::error::Error for EvalError {}

/// The result of running a graph.
#[derive(Debug, Clone)]
pub struct Evaluation {
    /// Node ids in the order they ran.
    pub order: Vec<String>,
    /// For each node, one tree per output port (in the component's output order).
    pub outputs: BTreeMap<String, Vec<Tree>>,
    /// Nodes whose outputs are not wired to anything.
    pub sinks: Vec<String>,
}

fn split_end(s: &str) -> Result<(&str, &str), EvalError> {
    s.rsplit_once('.')
        .filter(|(n, p)| !n.is_empty() && !p.is_empty())
        .ok_or_else(|| EvalError::BadWireEnd(s.to_string()))
}

/// A JSON literal becomes a tree. A JSON array is a list of items, except that
/// an array of three numbers is one point.
fn literal_tree(j: &serde_json::Value, ty: ValueType) -> Result<Tree, String> {
    let is_list = match (j, ty) {
        (serde_json::Value::Array(items), ValueType::Point) => {
            !items.is_empty() && items.iter().all(|i| i.is_array())
        }
        (serde_json::Value::Array(_), _) => true,
        _ => false,
    };
    if is_list {
        let items = j.as_array().expect("checked above");
        let vals: Result<Vec<Value>, String> =
            items.iter().map(|i| Value::from_json(i, ty)).collect();
        Ok(Tree::from_list(vals?))
    } else {
        Ok(Tree::from_item(Value::from_json(j, ty)?))
    }
}

pub fn evaluate(graph: &GraphFile, catalog: &Catalog) -> Result<Evaluation, EvalError> {
    // 1. Nodes and components.
    let mut index: HashMap<&str, usize> = HashMap::new();
    let mut comps: Vec<&dyn Component> = Vec::new();
    for (i, n) in graph.nodes.iter().enumerate() {
        if index.insert(n.id.as_str(), i).is_some() {
            return Err(EvalError::DuplicateNode(n.id.clone()));
        }
        let c = catalog
            .get(&n.component)
            .ok_or_else(|| EvalError::UnknownComponent {
                node: n.id.clone(),
                component: n.component.clone(),
                suggestions: catalog.suggest(&n.component),
            })?;
        comps.push(c);
    }

    // 2. Wires: (to node, to input index) -> (from node, from output index).
    let mut incoming: HashMap<(usize, usize), (usize, usize)> = HashMap::new();
    let mut has_outgoing = vec![false; graph.nodes.len()];
    let mut deps: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); graph.nodes.len()];
    for w in &graph.wires {
        let wire_name = format!("{} -> {}", w.from, w.to);
        let (fnode, fport) = split_end(&w.from)?;
        let (tnode, tport) = split_end(&w.to)?;
        let fi = *index.get(fnode).ok_or_else(|| EvalError::UnknownNode {
            wire: wire_name.clone(),
            node: fnode.to_string(),
        })?;
        let ti = *index.get(tnode).ok_or_else(|| EvalError::UnknownNode {
            wire: wire_name.clone(),
            node: tnode.to_string(),
        })?;
        let fspec = comps[fi].spec();
        let tspec = comps[ti].spec();
        let oi = fspec
            .output_index(fport)
            .ok_or_else(|| EvalError::UnknownPort {
                node: fnode.to_string(),
                port: fport.to_string(),
            })?;
        let ii = tspec
            .input_index(tport)
            .ok_or_else(|| EvalError::UnknownPort {
                node: tnode.to_string(),
                port: tport.to_string(),
            })?;
        let (from_ty, to_ty) = (fspec.outputs[oi].ty, tspec.inputs[ii].ty);
        if from_ty != to_ty {
            return Err(EvalError::TypeMismatch {
                wire: wire_name,
                from: from_ty,
                to: to_ty,
            });
        }
        if incoming.insert((ti, ii), (fi, oi)).is_some() {
            return Err(EvalError::MultipleWires {
                node: tnode.to_string(),
                port: tport.to_string(),
            });
        }
        has_outgoing[fi] = true;
        deps[ti].insert(fi);
    }

    // 3. Literals.
    let mut literals: HashMap<(usize, usize), Tree> = HashMap::new();
    for (ni, n) in graph.nodes.iter().enumerate() {
        let spec = comps[ni].spec();
        for (port, j) in &n.inputs {
            let ii = spec
                .input_index(port)
                .ok_or_else(|| EvalError::UnknownPort {
                    node: n.id.clone(),
                    port: port.clone(),
                })?;
            if incoming.contains_key(&(ni, ii)) {
                return Err(EvalError::WireAndLiteral {
                    node: n.id.clone(),
                    port: port.clone(),
                });
            }
            let t =
                literal_tree(j, spec.inputs[ii].ty).map_err(|reason| EvalError::BadLiteral {
                    node: n.id.clone(),
                    port: port.clone(),
                    reason,
                })?;
            literals.insert((ni, ii), t);
        }
    }

    // 4. Order (Kahn). Nodes with the same readiness run in file order.
    let mut remaining: Vec<usize> = deps.iter().map(BTreeSet::len).collect();
    let mut dependents: Vec<Vec<usize>> = vec![Vec::new(); graph.nodes.len()];
    for (ti, ds) in deps.iter().enumerate() {
        for &fi in ds {
            dependents[fi].push(ti);
        }
    }
    let mut ready: VecDeque<usize> = (0..graph.nodes.len())
        .filter(|&i| remaining[i] == 0)
        .collect();
    let mut order: Vec<usize> = Vec::new();
    while let Some(i) = ready.pop_front() {
        order.push(i);
        for &d in &dependents[i] {
            remaining[d] -= 1;
            if remaining[d] == 0 {
                ready.push_back(d);
            }
        }
    }
    if order.len() != graph.nodes.len() {
        let stuck = (0..graph.nodes.len())
            .filter(|i| !order.contains(i))
            .map(|i| graph.nodes[i].id.clone())
            .collect();
        return Err(EvalError::Cycle(stuck));
    }

    // 5. Run.
    let mut results: Vec<Vec<Tree>> = vec![Vec::new(); graph.nodes.len()];
    for &ni in &order {
        let node = &graph.nodes[ni];
        let spec = comps[ni].spec();
        let mut inputs: Vec<Tree> = Vec::with_capacity(spec.inputs.len());
        for (ii, port) in spec.inputs.iter().enumerate() {
            if let Some(&(fi, oi)) = incoming.get(&(ni, ii)) {
                inputs.push(results[fi][oi].clone());
            } else if let Some(t) = literals.get(&(ni, ii)) {
                inputs.push(t.clone());
            } else if let Some(d) = &port.default {
                inputs.push(Tree::from_item(d.clone()));
            } else {
                return Err(EvalError::MissingInput {
                    node: node.id.clone(),
                    port: port.name.clone(),
                });
            }
        }
        results[ni] = apply(comps[ni], &inputs).map_err(|message| EvalError::Component {
            node: node.id.clone(),
            message,
        })?;
    }

    let mut outputs = BTreeMap::new();
    for (i, n) in graph.nodes.iter().enumerate() {
        outputs.insert(n.id.clone(), std::mem::take(&mut results[i]));
    }
    Ok(Evaluation {
        order: order.iter().map(|&i| graph.nodes[i].id.clone()).collect(),
        outputs,
        sinks: graph
            .nodes
            .iter()
            .enumerate()
            .filter(|(i, _)| !has_outgoing[*i])
            .map(|(_, n)| n.id.clone())
            .collect(),
    })
}

const EMPTY: &[Value] = &[];

/// Append one component result to the output trees, checking it against the spec.
fn record(
    spec: &ComponentSpec,
    produced: Vec<Vec<Value>>,
    outs: &mut [Tree],
    path: &Path,
) -> Result<(), String> {
    if produced.len() != outs.len() {
        return Err(format!(
            "{} returned {} outputs but declares {}",
            spec.id,
            produced.len(),
            outs.len()
        ));
    }
    for (k, (o, vals)) in outs.iter_mut().zip(produced).enumerate() {
        if let Some(bad) = vals.iter().find(|v| v.ty() != spec.outputs[k].ty) {
            return Err(format!(
                "{} output '{}' is declared {} but produced {}",
                spec.id,
                spec.outputs[k].name,
                spec.outputs[k].ty,
                bad.ty()
            ));
        }
        o.extend(path, vals);
    }
    Ok(())
}

/// Run one component over its input trees, with list matching.
pub fn apply(comp: &dyn Component, inputs: &[Tree]) -> Result<Vec<Tree>, String> {
    let spec = comp.spec();
    let mut outs = vec![Tree::new(); spec.outputs.len()];

    let mut driver: BTreeSet<Path> = BTreeSet::new();
    for t in inputs {
        if t.branch_count() > 1 {
            driver.extend(t.branches().keys().cloned());
        }
    }
    if driver.is_empty() {
        let p = inputs
            .iter()
            .find_map(|t| t.branches().keys().next().cloned())
            .unwrap_or_else(Path::root);
        driver.insert(p);
    }

    for path in &driver {
        let mut lists: Vec<&[Value]> = Vec::with_capacity(inputs.len());
        for (i, t) in inputs.iter().enumerate() {
            let list: &[Value] = match t.branch_count() {
                0 => EMPTY,
                1 => t.branches().values().next().expect("one branch").as_slice(),
                _ => t
                    .branches()
                    .get(path)
                    .ok_or_else(|| {
                        format!(
                            "input '{}' has no branch at path {}",
                            spec.inputs[i].name, path
                        )
                    })?
                    .as_slice(),
            };
            lists.push(list);
        }
        for o in outs.iter_mut() {
            o.extend(path, std::iter::empty());
        }

        if spec.is_branch() {
            let mut skip = false;
            for (p, l) in spec.inputs.iter().zip(&lists) {
                if p.access == Access::Item {
                    match l.len() {
                        0 => skip = true,
                        1 => {}
                        n => {
                            return Err(format!(
                                "input '{}' of {} takes a single item but has {} at path {}",
                                p.name, spec.id, n, path
                            ));
                        }
                    }
                }
            }
            if skip {
                continue;
            }
            let produced = comp
                .compute_branch(&lists)
                .map_err(|e| format!("{} at path {path}: {e}", spec.id))?;
            record(spec, produced, &mut outs, path)?;
            continue;
        }

        if lists.is_empty() || lists.iter().any(|l| l.is_empty()) {
            continue;
        }
        let n = lists.iter().map(|l| l.len()).max().unwrap_or(0);
        for i in 0..n {
            let args: Vec<Value> = lists
                .iter()
                .map(|l| l[i.min(l.len() - 1)].clone())
                .collect();
            let produced = comp
                .compute(&args)
                .map_err(|e| format!("{} at path {path}, item {i}: {e}", spec.id))?;
            record(spec, produced, &mut outs, path)?;
        }
    }
    Ok(outs)
}
