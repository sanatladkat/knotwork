use knotwork_components::standard_catalog;
use knotwork_core::{Catalog, ComponentSpec, GraphFile, PortSpec, evaluate};
use serde_json::json;
use std::process::ExitCode;

const USAGE: &str = "\
knotwork: a small node-graph engine for visual programming

USAGE:
  knotwork run <graph.json> [--all] [--json]   Evaluate a graph
  knotwork components list [--json]            List every component
  knotwork components search <words...> [--json]
                                            Find components by task, e.g. \"divide evenly\"
  knotwork components describe <id> [--json]   Show a component's ports and types
  knotwork help

By default `run` prints only the final nodes (those with nothing wired after them);
--all prints every node.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match dispatch(&args) {
        Ok(out) => {
            println!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn dispatch(args: &[String]) -> Result<String, String> {
    let json = args.iter().any(|a| a == "--json");
    let all = args.iter().any(|a| a == "--all");
    let rest: Vec<&str> = args
        .iter()
        .map(String::as_str)
        .filter(|a| *a != "--json" && *a != "--all")
        .collect();
    let catalog = standard_catalog();
    match rest.as_slice() {
        [] | ["help"] | ["--help"] | ["-h"] => Ok(USAGE.to_string()),
        ["run", path] => run(path, &catalog, all, json),
        ["components", "list"] => Ok(list(&catalog, json)),
        ["components", "search", words @ ..] if !words.is_empty() => {
            Ok(search(&catalog, &words.join(" "), json))
        }
        ["components", "describe", id] => describe(&catalog, id, json),
        _ => Err(format!("unrecognised arguments.\n\n{USAGE}")),
    }
}

fn port_json(p: &PortSpec) -> serde_json::Value {
    json!({
        "name": p.name,
        "type": p.ty.name(),
        "description": p.description,
        "default": p.default.as_ref().map(|d| d.to_json()),
        "access": p.access.to_string(),
    })
}

fn spec_json(s: &ComponentSpec) -> serde_json::Value {
    json!({
        "id": s.id,
        "name": s.name,
        "category": s.category,
        "description": s.description,
        "keywords": s.keywords,
        "mode": if s.is_branch() { "branch" } else { "item" },
        "generic": s.is_generic(),
        "tree_behavior": s.tree_behavior(),
        "inputs": s.inputs.iter().map(port_json).collect::<Vec<_>>(),
        "outputs": s.outputs.iter().map(port_json).collect::<Vec<_>>(),
    })
}

fn pretty(v: &serde_json::Value) -> String {
    serde_json::to_string_pretty(v).expect("json is serialisable")
}

fn list(catalog: &Catalog, json: bool) -> String {
    if json {
        return pretty(&serde_json::Value::Array(
            catalog.specs().map(spec_json).collect(),
        ));
    }
    let mut lines = Vec::new();
    for s in catalog.specs() {
        lines.push(format!("{:<18} {:<9} {}", s.id, s.category, s.description));
    }
    lines.join("\n")
}

fn search(catalog: &Catalog, query: &str, json: bool) -> String {
    let hits = catalog.search(query);
    if json {
        let items: Vec<_> = hits
            .iter()
            .filter_map(|h| {
                let s = catalog.get(&h.id)?.spec();
                let mut v = spec_json(s);
                v["score"] = json!(h.score);
                Some(v)
            })
            .collect();
        return pretty(&serde_json::Value::Array(items));
    }
    if hits.is_empty() {
        return format!("no components match \"{query}\"");
    }
    hits.iter()
        .filter_map(|h| {
            let s = catalog.get(&h.id)?.spec();
            Some(format!(
                "{:<18} score {:<3} {}",
                s.id, h.score, s.description
            ))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn describe(catalog: &Catalog, id: &str, json: bool) -> Result<String, String> {
    let c = catalog.get(id).ok_or_else(|| {
        let near = catalog.suggest(id);
        let hint = if near.is_empty() {
            String::new()
        } else {
            format!(" Did you mean: {}?", near.join(", "))
        };
        format!("no component '{id}'.{hint} Try: knotwork components search <words>")
    })?;
    let s = c.spec();
    if json {
        return Ok(pretty(&spec_json(s)));
    }
    let port = |p: &PortSpec| {
        let default = p
            .default
            .as_ref()
            .map(|d| format!(" (default {d})"))
            .unwrap_or_default();
        let whole = if p.access == knotwork_core::Access::List {
            " [whole list]"
        } else {
            ""
        };
        format!(
            "    {:<10} {:<7} {}{}{}",
            p.name, p.ty, p.description, whole, default
        )
    };
    let mut out = format!("{} ({})\n{}\n", s.id, s.category, s.description);
    out.push_str(&format!("also known as: {}\n", s.keywords.join(", ")));
    out.push_str(&format!("lists and trees: {}\n", s.tree_behavior()));
    if s.is_generic() {
        out.push_str(
            "generic: every 'any' port is the same type, decided by what you wire or give it\n",
        );
    }
    out.push_str("inputs:\n");
    out.push_str(&s.inputs.iter().map(port).collect::<Vec<_>>().join("\n"));
    out.push_str("\noutputs:\n");
    out.push_str(&s.outputs.iter().map(port).collect::<Vec<_>>().join("\n"));
    Ok(out)
}

fn run(path: &str, catalog: &Catalog, all: bool, json: bool) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    let graph = GraphFile::from_json_str(&text)?;
    let ev = evaluate(&graph, catalog).map_err(|e| e.to_string())?;
    let shown: Vec<&String> = if all {
        ev.order.iter().collect()
    } else {
        ev.order.iter().filter(|id| ev.sinks.contains(id)).collect()
    };
    let spec_of = |id: &str| {
        let node = graph
            .nodes
            .iter()
            .find(|n| n.id == id)
            .expect("node exists");
        catalog.get(&node.component).expect("validated").spec()
    };
    if json {
        let mut nodes = serde_json::Map::new();
        for id in shown {
            let spec = spec_of(id);
            let mut ports = serde_json::Map::new();
            for (p, t) in spec.outputs.iter().zip(&ev.outputs[id.as_str()]) {
                ports.insert(p.name.clone(), t.to_json());
            }
            nodes.insert(id.clone(), serde_json::Value::Object(ports));
        }
        return Ok(pretty(&serde_json::Value::Object(nodes)));
    }
    let mut lines = Vec::new();
    for id in shown {
        let spec = spec_of(id);
        lines.push(format!("{id} ({})", spec.id));
        for (p, t) in spec.outputs.iter().zip(&ev.outputs[id.as_str()]) {
            for (path, vals) in t.branches() {
                let items: Vec<String> = vals.iter().map(|v| v.to_string()).collect();
                lines.push(format!("  {}: {path} [{}]", p.name, items.join(", ")));
            }
        }
    }
    Ok(lines.join("\n"))
}
