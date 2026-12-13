//! Graph evaluation: wiring, list matching, trees and every error path.

use knotwork_components::standard_catalog;
use knotwork_core::{EvalError, GraphFile, Tree, Value, evaluate};

fn run(json: &str) -> Result<knotwork_core::Evaluation, EvalError> {
    let g = GraphFile::from_json_str(json).expect("test graph parses");
    evaluate(&g, &standard_catalog())
}

fn numbers(t: &Tree) -> Vec<f64> {
    t.branches()
        .values()
        .flatten()
        .map(|v| match v {
            Value::Number(n) => *n,
            other => panic!("not a number: {other}"),
        })
        .collect()
}

#[test]
fn wires_pass_values_downstream() {
    let ev = run(r#"{
        "nodes": [
            {"id":"a","component":"number","inputs":{"value":4}},
            {"id":"sum","component":"add","inputs":{"b":1}}
        ],
        "wires": [{"from":"a.value","to":"sum.a"}]
    }"#)
    .unwrap();
    assert_eq!(numbers(&ev.outputs["sum"][0]), vec![5.0]);
    assert_eq!(ev.order, vec!["a", "sum"]);
    assert_eq!(ev.sinks, vec!["sum"]);
}

#[test]
fn defaults_fill_unconnected_inputs() {
    let ev = run(r#"{"nodes":[{"id":"s","component":"series","inputs":{"count":3}}]}"#).unwrap();
    assert_eq!(numbers(&ev.outputs["s"][0]), vec![0.0, 1.0, 2.0]);
}

#[test]
fn an_unwired_divide_or_multiply_uses_the_identity_not_zero() {
    let ev = run(r#"{"nodes":[
        {"id":"d","component":"divide","inputs":{"a":8}},
        {"id":"m","component":"multiply","inputs":{"a":8}}
    ]}"#)
    .unwrap();
    assert_eq!(numbers(&ev.outputs["d"][0]), vec![8.0]);
    assert_eq!(numbers(&ev.outputs["m"][0]), vec![8.0]);
}

#[test]
fn range_includes_both_ends() {
    let ev =
        run(r#"{"nodes":[{"id":"r","component":"range","inputs":{"from":0,"to":10,"steps":5}}]}"#)
            .unwrap();
    assert_eq!(
        numbers(&ev.outputs["r"][0]),
        vec![0.0, 2.0, 4.0, 6.0, 8.0, 10.0]
    );
}

#[test]
fn shorter_list_repeats_its_last_item() {
    // [1,2,3] + [10] -> [11,12,13]; [1,2,3] + [10,20] -> [11,22,23]
    let ev = run(r#"{"nodes":[
        {"id":"x","component":"add","inputs":{"a":[1,2,3],"b":[10]}},
        {"id":"y","component":"add","inputs":{"a":[1,2,3],"b":[10,20]}}
    ]}"#)
    .unwrap();
    assert_eq!(numbers(&ev.outputs["x"][0]), vec![11.0, 12.0, 13.0]);
    assert_eq!(numbers(&ev.outputs["y"][0]), vec![11.0, 22.0, 23.0]);
}

#[test]
fn a_list_flows_through_a_wire_and_geometry_is_built_per_item() {
    // x = 0,1,2 -> points (x,0,0); distance to the origin is x again.
    let ev = run(r#"{
        "nodes":[
            {"id":"xs","component":"series","inputs":{"start":0,"step":1,"count":3}},
            {"id":"p","component":"construct_point"},
            {"id":"o","component":"construct_point"},
            {"id":"d","component":"distance"}
        ],
        "wires":[
            {"from":"xs.series","to":"p.x"},
            {"from":"p.point","to":"d.a"},
            {"from":"o.point","to":"d.b"}
        ]
    }"#)
    .unwrap();
    assert_eq!(numbers(&ev.outputs["d"][0]), vec![0.0, 1.0, 2.0]);
}

#[test]
fn a_point_literal_is_one_point_and_nested_arrays_are_a_list() {
    let ev = run(r#"{"nodes":[
        {"id":"d","component":"distance","inputs":{"a":[0,0,0],"b":[[3,4,0],[0,0,5]]}}
    ]}"#)
    .unwrap();
    assert_eq!(numbers(&ev.outputs["d"][0]), vec![5.0, 5.0]);
}

#[test]
fn multi_branch_trees_run_per_path() {
    use knotwork_core::{Path, apply};
    let cat = standard_catalog();
    let add = cat.get("add").unwrap();
    let mut a = Tree::new();
    a.extend(&Path(vec![0]), [Value::Number(1.0), Value::Number(2.0)]);
    a.extend(&Path(vec![1]), [Value::Number(10.0)]);
    let b = Tree::from_item(Value::Number(100.0)); // single branch: reused for every path
    let out = apply(add, &[a, b]).unwrap();
    let r = out[0].branches();
    assert_eq!(
        r[&Path(vec![0])],
        vec![Value::Number(101.0), Value::Number(102.0)]
    );
    assert_eq!(r[&Path(vec![1])], vec![Value::Number(110.0)]);
}

#[test]
fn multi_branch_inputs_with_different_paths_are_an_error() {
    use knotwork_core::{Path, apply};
    let cat = standard_catalog();
    let add = cat.get("add").unwrap();
    let mut a = Tree::new();
    a.extend(&Path(vec![0]), [Value::Number(1.0)]);
    a.extend(&Path(vec![1]), [Value::Number(2.0)]);
    let mut b = Tree::new();
    b.extend(&Path(vec![0]), [Value::Number(1.0)]);
    b.extend(&Path(vec![2]), [Value::Number(2.0)]);
    let err = apply(add, &[a, b]).unwrap_err();
    assert!(err.contains("no branch at path"), "{err}");
}

// ---- errors ----

#[test]
fn unknown_component_is_reported_not_guessed() {
    let e = run(r#"{"nodes":[{"id":"n","component":"loft"}]}"#).unwrap_err();
    assert!(matches!(e, EvalError::UnknownComponent { .. }), "{e}");
}

#[test]
fn unknown_port_in_wire_and_literal() {
    let e = run(
        r#"{"nodes":[{"id":"a","component":"number"},{"id":"b","component":"add"}],
        "wires":[{"from":"a.nope","to":"b.a"}]}"#,
    )
    .unwrap_err();
    assert!(matches!(e, EvalError::UnknownPort { .. }), "{e}");
    let e = run(r#"{"nodes":[{"id":"b","component":"add","inputs":{"zzz":1}}]}"#).unwrap_err();
    assert!(matches!(e, EvalError::UnknownPort { .. }), "{e}");
}

#[test]
fn wires_must_connect_matching_types() {
    let e = run(r#"{"nodes":[{"id":"a","component":"number"},{"id":"d","component":"distance","inputs":{"b":[0,0,0]}}],
        "wires":[{"from":"a.value","to":"d.a"}]}"#)
    .unwrap_err();
    assert!(matches!(e, EvalError::TypeMismatch { .. }), "{e}");
}

#[test]
fn an_input_cannot_have_two_wires_or_a_wire_and_a_literal() {
    let two = run(r#"{"nodes":[{"id":"a","component":"number"},{"id":"b","component":"number"},{"id":"s","component":"add"}],
        "wires":[{"from":"a.value","to":"s.a"},{"from":"b.value","to":"s.a"}]}"#)
    .unwrap_err();
    assert!(matches!(two, EvalError::MultipleWires { .. }), "{two}");
    let both = run(
        r#"{"nodes":[{"id":"a","component":"number"},{"id":"s","component":"add","inputs":{"a":1}}],
        "wires":[{"from":"a.value","to":"s.a"}]}"#,
    )
    .unwrap_err();
    assert!(matches!(both, EvalError::WireAndLiteral { .. }), "{both}");
}

#[test]
fn missing_inputs_without_defaults_are_reported() {
    let e = run(r#"{"nodes":[{"id":"d","component":"distance"}]}"#).unwrap_err();
    assert!(matches!(e, EvalError::MissingInput { .. }), "{e}");
}

#[test]
fn bad_literals_are_reported() {
    let e = run(r#"{"nodes":[{"id":"a","component":"add","inputs":{"a":"hello"}}]}"#).unwrap_err();
    assert!(matches!(e, EvalError::BadLiteral { .. }), "{e}");
    let e =
        run(r#"{"nodes":[{"id":"d","component":"distance","inputs":{"a":[1,2],"b":[0,0,0]}}]}"#)
            .unwrap_err();
    assert!(matches!(e, EvalError::BadLiteral { .. }), "{e}");
}

#[test]
fn cycles_are_detected() {
    let e = run(
        r#"{"nodes":[{"id":"a","component":"add"},{"id":"b","component":"add"}],
        "wires":[{"from":"a.result","to":"b.a"},{"from":"b.result","to":"a.a"}]}"#,
    )
    .unwrap_err();
    match e {
        EvalError::Cycle(nodes) => assert_eq!(nodes, vec!["a", "b"]),
        other => panic!("expected a cycle, got {other}"),
    }
}

#[test]
fn duplicate_ids_and_bad_wire_syntax() {
    let e = run(r#"{"nodes":[{"id":"a","component":"number"},{"id":"a","component":"number"}]}"#)
        .unwrap_err();
    assert!(matches!(e, EvalError::DuplicateNode(_)), "{e}");
    let e =
        run(r#"{"nodes":[{"id":"a","component":"number"}],"wires":[{"from":"a","to":"a.value"}]}"#)
            .unwrap_err();
    assert!(matches!(e, EvalError::BadWireEnd(_)), "{e}");
}

#[test]
fn component_failures_name_the_node_and_item() {
    let e = run(r#"{"nodes":[{"id":"q","component":"divide","inputs":{"a":[1,2],"b":[1,0]}}]}"#)
        .unwrap_err();
    match e {
        EvalError::Component { node, message } => {
            assert_eq!(node, "q");
            assert!(
                message.contains("division by zero") && message.contains("item 1"),
                "{message}"
            );
        }
        other => panic!("{other}"),
    }
    let e =
        run(r#"{"nodes":[{"id":"s","component":"series","inputs":{"count":2.5}}]}"#).unwrap_err();
    assert!(matches!(e, EvalError::Component { .. }), "{e}");
}

#[test]
fn an_empty_list_produces_an_empty_result_not_an_error() {
    let ev = run(r#"{"nodes":[
        {"id":"s","component":"series","inputs":{"count":0}},
        {"id":"m","component":"multiply","inputs":{"b":2}}
    ],"wires":[{"from":"s.series","to":"m.a"}]}"#)
    .unwrap();
    assert_eq!(ev.outputs["m"][0].item_count(), 0);
}
