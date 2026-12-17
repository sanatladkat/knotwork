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
        /// "input" or "output": which side of the node the name was looked up on.
        side: &'static str,
        /// The names that do exist on that side, so the caller can fix it in one step.
        valid: Vec<String>,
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
    GenericConflict {
        node: String,
        port: String,
        expected: ValueType,
        found: ValueType,
    },
    UnboundGeneric(String),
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
            UnknownPort {
                node,
                port,
                side,
                valid,
            } => write!(
                f,
                "node '{node}' has no {side} port '{port}'. Its {side}s are: {}",
                valid.join(", ")
            ),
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
            GenericConflict {
                node,
                port,
                expected,
                found,
            } => write!(
                f,
                "input '{node}.{port}' is {found}, but the other generic ports of '{node}' are {expected}; all 'any' ports of a component must be the same type"
            ),
            UnboundGeneric(node) => write!(
                f,
                "cannot tell the type of the generic ports on '{node}'; wire or give a value to one of its 'any' inputs"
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

/// A JSON literal becomes a tree. A JSON array is a list of items, except that on a
/// fixed `point` port an array of three numbers is one point. On a generic port an
/// array is always a list.
fn literal_tree(j: &serde_json::Value, ty: ValueType, generic: bool) -> Result<Tree, String> {
    let is_list = match (j, ty) {
        (serde_json::Value::Array(_), _) if generic => true,
        (serde_json::Value::Array(items), ValueType::Point) => {
            !items.is_empty() && items.iter().all(|i| i.is_array())
        }
        // A vector is `[x, y, z]` or `{"vector": [x, y, z]}`; a list holds several of either.
        (serde_json::Value::Array(items), ValueType::Vector) => {
            !items.is_empty() && items.iter().all(|i| i.is_array() || i.is_object())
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

/// Fix the single concrete type shared by a component's generic ports.
fn bind(
    bound: &mut Option<ValueType>,
    ty: ValueType,
    node: &str,
    port: &str,
) -> Result<(), EvalError> {
    match bound {
        None => {
            *bound = Some(ty);
            Ok(())
        }
        Some(b) if *b == ty => Ok(()),
        Some(b) => Err(EvalError::GenericConflict {
            node: node.to_string(),
            port: port.to_string(),
            expected: *b,
            found: ty,
        }),
    }
}

struct WireInfo {
    from_node: usize,
    from_out: usize,
    name: String,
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

    // 2. Wires: which node and port each input comes from. Types are checked later,
    //    once generic ports have been resolved.
    let mut incoming: HashMap<(usize, usize), WireInfo> = HashMap::new();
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
        let oi = comps[fi]
            .spec()
            .output_index(fport)
            .ok_or_else(|| EvalError::UnknownPort {
                node: fnode.to_string(),
                port: fport.to_string(),
                side: "output",
                valid: comps[fi]
                    .spec()
                    .outputs
                    .iter()
                    .map(|p| p.name.clone())
                    .collect(),
            })?;
        let ii = comps[ti]
            .spec()
            .input_index(tport)
            .ok_or_else(|| EvalError::UnknownPort {
                node: tnode.to_string(),
                port: tport.to_string(),
                side: "input",
                valid: comps[ti]
                    .spec()
                    .inputs
                    .iter()
                    .map(|p| p.name.clone())
                    .collect(),
            })?;
        let info = WireInfo {
            from_node: fi,
            from_out: oi,
            name: wire_name,
        };
        if incoming.insert((ti, ii), info).is_some() {
            return Err(EvalError::MultipleWires {
                node: tnode.to_string(),
                port: tport.to_string(),
            });
        }
        has_outgoing[fi] = true;
        deps[ti].insert(fi);
    }

    // 3. Order (Kahn). Nodes with the same readiness run in file order.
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

    // 4. Types and literals, in run order so every node's inputs are already resolved.
    //    All generic ports of a node are bound to one concrete type.
    let mut out_types: Vec<Vec<ValueType>> = vec![Vec::new(); graph.nodes.len()];
    let mut literals: HashMap<(usize, usize), Tree> = HashMap::new();
    for &ni in &order {
        let node = &graph.nodes[ni];
        let spec = comps[ni].spec();
        let mut bound: Option<ValueType> = None;

        for (ii, port) in spec.inputs.iter().enumerate() {
            if let Some(w) = incoming.get(&(ni, ii)) {
                let upstream = out_types[w.from_node][w.from_out];
                if port.ty == ValueType::Any {
                    bind(&mut bound, upstream, &node.id, &port.name)?;
                } else if port.ty != upstream {
                    return Err(EvalError::TypeMismatch {
                        wire: w.name.clone(),
                        from: upstream,
                        to: port.ty,
                    });
                }
            }
        }

        for (pname, j) in &node.inputs {
            let ii = spec
                .input_index(pname)
                .ok_or_else(|| EvalError::UnknownPort {
                    node: node.id.clone(),
                    port: pname.clone(),
                    side: "input",
                    valid: spec.inputs.iter().map(|p| p.name.clone()).collect(),
                })?;
            if incoming.contains_key(&(ni, ii)) {
                return Err(EvalError::WireAndLiteral {
                    node: node.id.clone(),
                    port: pname.clone(),
                });
            }
            let bad = |reason: String| EvalError::BadLiteral {
                node: node.id.clone(),
                port: pname.clone(),
                reason,
            };
            let generic = spec.inputs[ii].ty == ValueType::Any;
            let ty = if generic {
                let t = Value::infer_type(j).map_err(bad)?;
                bind(&mut bound, t, &node.id, pname)?;
                t
            } else {
                spec.inputs[ii].ty
            };
            let tree = literal_tree(j, ty, generic).map_err(bad)?;
            literals.insert((ni, ii), tree);
        }

        // A generic input that is neither wired nor given a value may still have a default.
        for (ii, port) in spec.inputs.iter().enumerate() {
            if port.ty == ValueType::Any
                && !incoming.contains_key(&(ni, ii))
                && !literals.contains_key(&(ni, ii))
                && let Some(d) = &port.default
            {
                bind(&mut bound, d.ty(), &node.id, &port.name)?;
            }
        }

        let mut outs = Vec::with_capacity(spec.outputs.len());
        for p in &spec.outputs {
            if p.ty != ValueType::Any {
                outs.push(p.ty);
                continue;
            }
            match bound {
                Some(t) => outs.push(t),
                None => {
                    // Say which input is missing if that is the cause.
                    if let Some((_, port)) = spec.inputs.iter().enumerate().find(|(ii, port)| {
                        port.ty == ValueType::Any
                            && !incoming.contains_key(&(ni, *ii))
                            && !literals.contains_key(&(ni, *ii))
                            && port.default.is_none()
                    }) {
                        return Err(EvalError::MissingInput {
                            node: node.id.clone(),
                            port: port.name.clone(),
                        });
                    }
                    return Err(EvalError::UnboundGeneric(node.id.clone()));
                }
            }
        }
        out_types[ni] = outs;
    }

    // 5. Run.
    let mut results: Vec<Vec<Tree>> = vec![Vec::new(); graph.nodes.len()];
    for &ni in &order {
        let node = &graph.nodes[ni];
        let spec = comps[ni].spec();
        let mut inputs: Vec<Tree> = Vec::with_capacity(spec.inputs.len());
        for (ii, port) in spec.inputs.iter().enumerate() {
            if let Some(w) = incoming.get(&(ni, ii)) {
                inputs.push(results[w.from_node][w.from_out].clone());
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
/// A generic output must have the type the generic inputs have (`bound`), when known.
fn record(
    spec: &ComponentSpec,
    bound: Option<ValueType>,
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
        let port = &spec.outputs[k];
        let expected = if port.ty == ValueType::Any {
            bound
        } else {
            Some(port.ty)
        };
        if let Some(e) = expected
            && let Some(bad) = vals.iter().find(|v| v.ty() != e)
        {
            return Err(format!(
                "{} output '{}' is declared {} but produced {}",
                spec.id,
                port.name,
                e,
                bad.ty()
            ));
        }
        o.extend(path, vals);
    }
    Ok(())
}

/// The one type shared by the generic inputs, read from the data. All values on generic
/// inputs must have it.
fn bound_type(spec: &ComponentSpec, inputs: &[Tree]) -> Result<Option<ValueType>, String> {
    let mut bound: Option<ValueType> = None;
    for (p, t) in spec.inputs.iter().zip(inputs) {
        if p.ty != ValueType::Any {
            continue;
        }
        for v in t.branches().values().flatten() {
            match bound {
                None => bound = Some(v.ty()),
                Some(b) if b == v.ty() => {}
                Some(b) => {
                    return Err(format!(
                        "generic inputs of {} mix {} and {} values",
                        spec.id,
                        b,
                        v.ty()
                    ));
                }
            }
        }
    }
    Ok(bound)
}

/// Run one component over its input trees, with list matching.
pub fn apply(comp: &dyn Component, inputs: &[Tree]) -> Result<Vec<Tree>, String> {
    let spec = comp.spec();
    let bound = bound_type(spec, inputs)?;
    if spec.restructures {
        let outs = comp
            .compute_tree(inputs)
            .map_err(|e| format!("{}: {e}", spec.id))?;
        if outs.len() != spec.outputs.len() {
            return Err(format!(
                "{} returned {} outputs, expected {}",
                spec.id,
                outs.len(),
                spec.outputs.len()
            ));
        }
        return Ok(outs);
    }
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
                        let shape = |t: &Tree| {
                            t.branches()
                                .iter()
                                .take(4)
                                .map(|(p, l)| format!("{p}:{}", l.len()))
                                .collect::<Vec<_>>()
                                .join(" ")
                                + if t.branch_count() > 4 { " …" } else { "" }
                        };
                        format!(
                            "input '{}' has no branch at path {} (it has {} branches: {}). The inputs have different branch structures; use flatten, graft or partition to line them up",
                            spec.inputs[i].name,
                            path,
                            t.branch_count(),
                            shape(t)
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
            record(spec, bound, produced, &mut outs, path)?;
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
            record(spec, bound, produced, &mut outs, path)?;
        }
    }
    Ok(outs)
}
