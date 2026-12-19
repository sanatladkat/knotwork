//! A Model Context Protocol server over the knotwork catalog.
//!
//! It speaks both protocol eras. A request that carries
//! `params._meta["io.modelcontextprotocol/protocolVersion"]` is treated as the
//! stateless 2026-07-28 revision; anything else follows the older `initialize`
//! handshake. Tool failures are reported as `isError` results, protocol faults as
//! JSON-RPC errors.

use knotwork_core::report::{run_to_json, spec_to_json, spec_to_text};
use knotwork_core::{Catalog, GraphFile, evaluate};
use serde_json::{Value, json};

const META_VERSION: &str = "io.modelcontextprotocol/protocolVersion";
const META_CAPS: &str = "io.modelcontextprotocol/clientCapabilities";
const META_SERVER: &str = "io.modelcontextprotocol/serverInfo";
const MODERN: &str = "2026-07-28";
const LEGACY: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
const MAX_NODES: usize = 500;
const MAX_ITEMS: usize = 200;

pub const INSTRUCTIONS: &str = "Knotwork builds geometry from a fixed catalog of components. \
Never invent a component id. Workflow: search_components with a plain description of the task, \
describe_component to see ports, types and defaults, then write a graph \
{\"nodes\":[{\"id\",\"component\",\"inputs\":{...}}],\"wires\":[{\"from\":\"node.port\",\"to\":\"node.port\"}]}, \
check it with validate_graph, and run it with run_graph. Errors name the problem: an unknown component gets the nearest real names, and \
an unknown port gets the ports that do exist.";

fn ok(id: &Value, mut result: Value, modern: bool) -> Value {
    if modern {
        result["resultType"] = json!("complete");
    }
    json!({"jsonrpc":"2.0","id":id,"result":result})
}

fn err(id: &Value, code: i64, message: &str, data: Option<Value>) -> Value {
    let mut e = json!({"code":code,"message":message});
    if let Some(d) = data {
        e["data"] = d;
    }
    json!({"jsonrpc":"2.0","id":id,"error":e})
}

/// Handle one raw line. Returns the line to send back, or `None` for notifications.
pub fn handle_line(catalog: &Catalog, line: &str) -> Option<String> {
    let reply = match serde_json::from_str::<Value>(line) {
        Err(e) => Some(err(
            &Value::Null,
            -32700,
            &format!("parse error: {e}"),
            None,
        )),
        Ok(msg) => handle_message(catalog, &msg),
    };
    reply.map(|r| r.to_string())
}

/// Handle one parsed message. Returns `None` for notifications.
pub fn handle_message(catalog: &Catalog, msg: &Value) -> Option<Value> {
    if msg.is_array() {
        return Some(err(&Value::Null, -32600, "batches are not supported", None));
    }
    let Some(method) = msg.get("method").and_then(Value::as_str) else {
        // A response or a malformed request. Responses to us are ignored.
        if msg.get("id").is_some() && msg.get("result").is_none() && msg.get("error").is_none() {
            return Some(err(&msg["id"], -32600, "invalid request", None));
        }
        return None;
    };
    let Some(id) = msg.get("id") else {
        return None; // notification
    };
    if !(id.is_string() || id.is_number()) {
        return Some(err(
            &Value::Null,
            -32600,
            "id must be a string or number",
            None,
        ));
    }
    let params = msg.get("params").cloned().unwrap_or(Value::Null);
    let meta = params.get("_meta");
    let modern = meta.and_then(|m| m.get(META_VERSION)).is_some();

    if modern {
        let requested = meta
            .and_then(|m| m.get(META_VERSION))
            .and_then(Value::as_str);
        let Some(requested) = requested else {
            return Some(err(id, -32602, "protocolVersion must be a string", None));
        };
        if meta.and_then(|m| m.get(META_CAPS)).is_none() {
            return Some(err(id, -32602, "clientCapabilities is required", None));
        }
        if requested != MODERN {
            return Some(err(
                id,
                -32022,
                "unsupported protocol version",
                Some(json!({"supported":[MODERN],"requested":requested})),
            ));
        }
    }

    Some(match method {
        "server/discover" if modern => ok(
            id,
            json!({
                "supportedVersions": [MODERN, LEGACY[0]],
                "capabilities": {"tools": {}},
                "_meta": {META_SERVER: server_info()},
                "instructions": INSTRUCTIONS,
            }),
            true,
        ),
        "initialize" if !modern => {
            let asked = params
                .get("protocolVersion")
                .and_then(Value::as_str)
                .unwrap_or("");
            let version = if LEGACY.contains(&asked) {
                asked
            } else {
                LEGACY[0]
            };
            ok(
                id,
                json!({
                    "protocolVersion": version,
                    "capabilities": {"tools": {"listChanged": false}},
                    "serverInfo": server_info(),
                    "instructions": INSTRUCTIONS,
                }),
                false,
            )
        }
        "ping" => ok(id, json!({}), modern),
        "tools/list" => ok(id, json!({"tools": tool_definitions()}), modern),
        "tools/call" => match call_tool(catalog, &params) {
            Ok(result) => ok(id, result, modern),
            Err(message) => err(id, -32602, &message, None),
        },
        other => err(id, -32601, &format!("method not found: {other}"), None),
    })
}

fn server_info() -> Value {
    json!({"name":"knotwork","version":env!("CARGO_PKG_VERSION")})
}

fn tool_definitions() -> Value {
    json!([
        {
            "name": "search_components",
            "description": "Find components by what you want to do, in plain words (e.g. \"divide evenly\", \"distance between points\"). Always search before writing a graph.",
            "inputSchema": {"type":"object","properties":{
                "query":{"type":"string"},
                "limit":{"type":"integer","minimum":1,"maximum":50,"default":8}
            },"required":["query"]}
        },
        {
            "name": "describe_component",
            "description": "Full spec of one component: ports, types, defaults, list and tree behaviour. An unknown id returns the nearest real ones.",
            "inputSchema": {"type":"object","properties":{"id":{"type":"string"}},"required":["id"]}
        },
        {
            "name": "list_components",
            "description": "List every component id with a one-line description, optionally for one category.",
            "inputSchema": {"type":"object","properties":{"category":{"type":"string"}}}
        },
        {
            "name": "validate_graph",
            "description": "Check a graph without trusting it: unknown components, ports, type mismatches, cycles. Runs it too, so run-time errors are reported.",
            "inputSchema": {"type":"object","properties":{"graph":{"type":"object"}},"required":["graph"]}
        },
        {
            "name": "run_graph",
            "description": "Run a graph and return the outputs of its final nodes (or all nodes with show=\"all\"). Long lists are cut to the first 200 items per branch.",
            "inputSchema": {"type":"object","properties":{
                "graph":{"type":"object"},
                "show":{"type":"string","enum":["final","all"],"default":"final"}
            },"required":["graph"]}
        }
    ])
}

/// A tool result. `text` is what a model reads, so it is kept short: compact JSON unless the
/// caller passes a tighter plain-text form. `structuredContent` carries the full data for
/// programs.
fn text_result(value: &Value, is_error: bool) -> Value {
    text_result_with(value, value.to_string(), is_error)
}

fn text_result_with(value: &Value, text: String, is_error: bool) -> Value {
    let mut r = json!({"content":[{"type":"text","text":text}],"structuredContent":value});
    if is_error {
        r["isError"] = json!(true);
    }
    r
}

fn fail(message: impl Into<String>) -> Value {
    text_result(&json!({"error": message.into()}), true)
}

fn call_tool(catalog: &Catalog, params: &Value) -> Result<Value, String> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or("tools/call needs a tool name")?;
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    if !args.is_object() {
        return Err("arguments must be an object".into());
    }
    let string_arg = |key: &str| -> Result<String, String> {
        args.get(key)
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| format!("argument '{key}' is required and must be a string"))
    };
    match name {
        "search_components" => {
            let query = string_arg("query")?;
            let limit = args
                .get("limit")
                .and_then(Value::as_u64)
                .unwrap_or(8)
                .clamp(1, 50) as usize;
            let hits: Vec<Value> = catalog
                .search(&query)
                .into_iter()
                .take(limit)
                .filter_map(|h| {
                    let c = catalog.get(&h.id)?;
                    let s = c.spec();
                    Some(json!({
                        "id": s.id, "name": s.name, "category": s.category,
                        "description": s.description, "score": h.score,
                        "inputs": s.inputs.iter().map(|p| format!("{}: {}", p.name, p.ty.name())).collect::<Vec<_>>(),
                        "outputs": s.outputs.iter().map(|p| format!("{}: {}", p.name, p.ty.name())).collect::<Vec<_>>(),
                    }))
                })
                .collect();
            if hits.is_empty() {
                return Ok(text_result(
                    &json!({"results": [], "hint": "No match. Try other words, or list_components to browse."}),
                    false,
                ));
            }
            let text = hits
                .iter()
                .map(|h| {
                    format!(
                        "{} ({} -> {}): {}",
                        h["id"].as_str().unwrap_or(""),
                        h["inputs"]
                            .as_array()
                            .map(|a| a
                                .iter()
                                .filter_map(Value::as_str)
                                .collect::<Vec<_>>()
                                .join(", "))
                            .unwrap_or_default(),
                        h["outputs"]
                            .as_array()
                            .map(|a| a
                                .iter()
                                .filter_map(Value::as_str)
                                .collect::<Vec<_>>()
                                .join(", "))
                            .unwrap_or_default(),
                        h["description"].as_str().unwrap_or("")
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            Ok(text_result_with(&json!({"results": hits}), text, false))
        }
        "describe_component" => {
            let id = string_arg("id")?;
            match catalog.get(&id) {
                Some(c) => Ok(text_result_with(
                    &spec_to_json(c.spec()),
                    spec_to_text(c.spec()),
                    false,
                )),
                None => Ok(text_result(
                    &json!({"error": format!("no component '{id}'"), "did_you_mean": catalog.suggest(&id)}),
                    true,
                )),
            }
        }
        "list_components" => {
            let category = args.get("category").and_then(Value::as_str);
            let list: Vec<Value> = catalog
                .specs()
                .filter(|s| category.is_none_or(|c| s.category.eq_ignore_ascii_case(c)))
                .map(|s| json!({"id":s.id,"category":s.category,"description":s.description}))
                .collect();
            Ok(text_result(&json!({"components": list}), false))
        }
        "validate_graph" | "run_graph" => {
            let Some(graph_json) = args.get("graph").filter(|g| g.is_object()) else {
                return Err("argument 'graph' is required and must be an object".into());
            };
            let show_all = args.get("show").and_then(Value::as_str) == Some("all");
            Ok(run(catalog, graph_json, name == "run_graph", show_all))
        }
        other => Err(format!("unknown tool '{other}'")),
    }
}

fn run(catalog: &Catalog, graph_json: &Value, want_outputs: bool, show_all: bool) -> Value {
    let node_count = graph_json
        .get("nodes")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    if node_count > MAX_NODES {
        return fail(format!(
            "graph has {node_count} nodes; the limit is {MAX_NODES}"
        ));
    }
    let graph = match GraphFile::from_json_str(&graph_json.to_string()) {
        Ok(g) => g,
        Err(e) => return fail(format!("not a valid graph: {e}")),
    };
    let ev = match evaluate(&graph, catalog) {
        Ok(ev) => ev,
        Err(e) => return fail(e.to_string()),
    };
    if !want_outputs {
        return text_result(
            &json!({"valid": true, "nodes": graph.nodes.len(), "order": ev.order}),
            false,
        );
    }
    let report = run_to_json(&graph, catalog, &ev, show_all, MAX_ITEMS);
    let mut out = json!({"outputs": report.nodes});
    if !report.notes.is_empty() {
        out["truncated"] = json!(report.notes);
    }
    text_result(&out, false)
}
