use knotwork_components::standard_catalog;
use knotwork_mcp::{handle_line, handle_message};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

fn modern(id: u32, method: &str, mut params: Value) -> Value {
    params["_meta"] = json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": {}
    });
    json!({"jsonrpc":"2.0","id":id,"method":method,"params":params})
}

fn legacy(id: u32, method: &str, params: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"method":method,"params":params})
}

fn call(method_msg: Value) -> Value {
    handle_message(&standard_catalog(), &method_msg).expect("a reply")
}

fn tool(name: &str, args: Value) -> Value {
    call(modern(
        1,
        "tools/call",
        json!({"name":name,"arguments":args}),
    ))
}

fn structured(reply: &Value) -> &Value {
    &reply["result"]["structuredContent"]
}

const HELLO: &str = include_str!("../../../examples/hello.json");

#[test]
fn discover_reports_versions_and_instructions() {
    let r = call(modern(1, "server/discover", json!({})));
    assert_eq!(r["result"]["resultType"], "complete");
    assert_eq!(r["result"]["supportedVersions"][0], "2026-07-28");
    assert_eq!(
        r["result"]["_meta"]["io.modelcontextprotocol/serverInfo"]["name"],
        "knotwork"
    );
    assert!(
        r["result"]["instructions"]
            .as_str()
            .unwrap()
            .contains("Never invent")
    );
}

#[test]
fn modern_requests_missing_meta_fields_are_rejected() {
    let no_caps = json!({"jsonrpc":"2.0","id":1,"method":"tools/list","params":
        {"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28"}}});
    assert_eq!(call(no_caps)["error"]["code"], -32602);

    let old = json!({"jsonrpc":"2.0","id":1,"method":"tools/list","params":{"_meta":{
        "io.modelcontextprotocol/protocolVersion":"2030-01-01",
        "io.modelcontextprotocol/clientCapabilities":{}}}});
    let r = call(old);
    assert_eq!(r["error"]["code"], -32022);
    assert_eq!(r["error"]["data"]["requested"], "2030-01-01");
}

#[test]
fn legacy_handshake_works_without_result_type() {
    let r = call(legacy(
        1,
        "initialize",
        json!({"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"1"}}),
    ));
    assert_eq!(r["result"]["protocolVersion"], "2025-06-18");
    assert!(r["result"].get("resultType").is_none());
    assert_eq!(r["result"]["serverInfo"]["name"], "knotwork");

    let unknown = call(legacy(
        2,
        "initialize",
        json!({"protocolVersion":"1999-01-01"}),
    ));
    assert_eq!(unknown["result"]["protocolVersion"], "2025-11-25");

    let list = call(legacy(3, "tools/list", json!({})));
    assert_eq!(list["result"]["tools"].as_array().unwrap().len(), 5);
}

#[test]
fn notifications_get_no_reply() {
    let c = standard_catalog();
    let n = json!({"jsonrpc":"2.0","method":"notifications/initialized"});
    assert!(handle_message(&c, &n).is_none());
}

#[test]
fn protocol_faults_are_json_rpc_errors() {
    let c = standard_catalog();
    let bad = handle_line(&c, "{not json").unwrap();
    assert!(bad.contains("-32700"));
    let batch = handle_line(&c, "[]").unwrap();
    assert!(batch.contains("-32600"));
    assert_eq!(
        call(modern(1, "nope/nothing", json!({})))["error"]["code"],
        -32601
    );
    assert_eq!(
        call(modern(
            1,
            "tools/call",
            json!({"name":"bogus","arguments":{}})
        ))["error"]["code"],
        -32602
    );
    assert_eq!(
        call(modern(
            1,
            "tools/call",
            json!({"name":"search_components","arguments":{}})
        ))["error"]["code"],
        -32602
    );
}

#[test]
fn every_tool_has_a_schema_and_a_valid_name() {
    let r = call(modern(1, "tools/list", json!({})));
    for t in r["result"]["tools"].as_array().unwrap() {
        let name = t["name"].as_str().unwrap();
        assert!(
            name.chars()
                .all(|c| c.is_ascii_alphanumeric() || "_.-".contains(c))
        );
        assert_eq!(t["inputSchema"]["type"], "object");
        assert!(!t["description"].as_str().unwrap().is_empty());
    }
}

#[test]
fn search_finds_the_right_component() {
    let r = tool(
        "search_components",
        json!({"query":"divide evenly","limit":3}),
    );
    assert_eq!(structured(&r)["results"][0]["id"], "range");
    assert!(r["result"].get("isError").is_none());

    let none = tool("search_components", json!({"query":"zzzqqq"}));
    assert_eq!(structured(&none)["results"].as_array().unwrap().len(), 0);
}

#[test]
fn describe_and_list() {
    let r = tool("describe_component", json!({"id":"distance"}));
    assert_eq!(structured(&r)["id"], "distance");

    let miss = tool("describe_component", json!({"id":"distnce"}));
    assert_eq!(miss["result"]["isError"], true);
    assert!(
        structured(&miss)["did_you_mean"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "distance")
    );

    let all = tool("list_components", json!({}));
    assert_eq!(
        structured(&all)["components"].as_array().unwrap().len(),
        106
    );
    let geo = tool("list_components", json!({"category":"Geometry"}));
    assert_eq!(structured(&geo)["components"].as_array().unwrap().len(), 13);
}

#[test]
fn run_graph_returns_final_outputs() {
    let graph: Value = serde_json::from_str(HELLO).unwrap();
    let r = tool("run_graph", json!({"graph":graph}));
    assert!(r["result"].get("isError").is_none(), "{r}");
    let out = &structured(&r)["outputs"];
    assert!(out.get("dist").is_some() && out.get("seg").is_some());
    assert!(out.get("xs").is_none(), "only final nodes by default");

    let all = tool("run_graph", json!({"graph":graph,"show":"all"}));
    assert!(structured(&all)["outputs"].get("xs").is_some());
}

#[test]
fn validate_graph_reports_errors_as_tool_errors() {
    let bad = json!({"nodes":[{"id":"a","component":"distnce"}],"wires":[]});
    let r = tool("validate_graph", json!({"graph":bad}));
    assert_eq!(r["result"]["isError"], true);
    assert!(
        structured(&r)["error"]
            .as_str()
            .unwrap()
            .contains("distance")
    );

    let graph: Value = serde_json::from_str(HELLO).unwrap();
    let ok = tool("validate_graph", json!({"graph":graph}));
    assert_eq!(structured(&ok)["valid"], true);

    let not_a_graph = tool("run_graph", json!({"graph":{"nodes":"x"}}));
    assert_eq!(not_a_graph["result"]["isError"], true);
}

#[test]
fn oversized_graphs_and_outputs_are_limited() {
    let nodes: Vec<Value> = (0..501)
        .map(|i| json!({"id":format!("n{i}"),"component":"number"}))
        .collect();
    let r = tool("run_graph", json!({"graph":{"nodes":nodes,"wires":[]}}));
    assert_eq!(r["result"]["isError"], true);
    assert!(structured(&r)["error"].as_str().unwrap().contains("limit"));

    let big = json!({"nodes":[{"id":"s","component":"series","inputs":{"start":0,"step":1,"count":1000}}],"wires":[]});
    let r = tool("run_graph", json!({"graph":big}));
    let items = structured(&r)["outputs"]["s"]["series"]["{0}"]
        .as_array()
        .unwrap()
        .len();
    assert_eq!(items, 200);
    assert_eq!(structured(&r)["truncated"].as_array().unwrap().len(), 1);
}

#[test]
fn stdio_process_round_trip() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_knotwork-mcp"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let lines = [
        legacy(1, "initialize", json!({"protocolVersion":"2025-11-25"})).to_string(),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}).to_string(),
        legacy(
            2,
            "tools/call",
            json!({"name":"search_components","arguments":{"query":"distance"}}),
        )
        .to_string(),
    ];
    for l in &lines {
        writeln!(stdin, "{l}").unwrap();
    }
    drop(stdin); // EOF: the server must exit
    let mut replies = Vec::new();
    let mut buf = String::new();
    while out.read_line(&mut buf).unwrap() > 0 {
        replies.push(serde_json::from_str::<Value>(buf.trim()).unwrap());
        buf.clear();
    }
    assert_eq!(replies.len(), 2, "the notification must not be answered");
    assert_eq!(replies[0]["id"], 1);
    assert_eq!(
        replies[1]["result"]["structuredContent"]["results"][0]["id"],
        "distance"
    );
    assert!(child.wait().unwrap().success());
}

#[test]
fn model_facing_text_is_short() {
    // describe: plain text well under half the size of the pretty JSON, same facts
    let r = tool("describe_component", json!({"id":"range"}));
    let text = r["result"]["content"][0]["text"].as_str().unwrap();
    let full = serde_json::to_string_pretty(structured(&r)).unwrap();
    assert!(
        text.len() * 2 < full.len(),
        "{} vs {}",
        text.len(),
        full.len()
    );
    for fact in [
        "from: number = 0.0",
        "steps: number = 10.0",
        "out: values: number",
        "lists:",
    ] {
        assert!(text.contains(fact), "missing {fact:?} in {text}");
    }
    // search: one line per hit
    let r = tool(
        "search_components",
        json!({"query":"divide evenly","limit":3}),
    );
    let text = r["result"]["content"][0]["text"].as_str().unwrap();
    assert_eq!(text.lines().count(), 3);
    assert!(text.starts_with("range ("));
    // run results: compact JSON, no indentation
    let graph: Value = serde_json::from_str(HELLO).unwrap();
    let r = tool("run_graph", json!({"graph":graph}));
    let text = r["result"]["content"][0]["text"].as_str().unwrap();
    assert!(!text.contains('\n'));
}

#[test]
fn a_wrong_port_name_lists_the_right_ones() {
    let bad =
        json!({"nodes":[{"id":"r","component":"range","inputs":{"from":0,"end":10}}],"wires":[]});
    let r = tool("run_graph", json!({"graph":bad}));
    let msg = structured(&r)["error"].as_str().unwrap();
    assert!(msg.contains("no input port 'end'"), "{msg}");
    assert!(msg.contains("from, to, steps"), "{msg}");

    let bad_wire = json!({"nodes":[{"id":"r","component":"range"},{"id":"s","component":"sum"}],
        "wires":[{"from":"r.vals","to":"s.values"}]});
    let r = tool("validate_graph", json!({"graph":bad_wire}));
    let msg = structured(&r)["error"].as_str().unwrap();
    assert!(
        msg.contains("no output port 'vals'") && msg.contains("values"),
        "{msg}"
    );
}
