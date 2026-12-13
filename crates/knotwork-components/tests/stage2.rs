//! Behaviour of the stage 2 components and of branch-mode evaluation.

use knotwork_components::standard_catalog;
use knotwork_core::{EvalError, GraphFile, Path, Tree, Value, apply, evaluate};

fn run(json: &str) -> Result<knotwork_core::Evaluation, EvalError> {
    let g = GraphFile::from_json_str(json).expect("test graph parses");
    evaluate(&g, &standard_catalog())
}

fn nums(t: &Tree) -> Vec<f64> {
    t.branches()
        .values()
        .flatten()
        .map(|v| match v {
            Value::Number(n) => *n,
            other => panic!("not a number: {other}"),
        })
        .collect()
}

/// Run one node with the given literal inputs and return its first output as numbers.
fn one(component: &str, inputs: &str) -> Vec<f64> {
    let ev = run(&format!(
        r#"{{"nodes":[{{"id":"n","component":"{component}","inputs":{inputs}}}]}}"#
    ))
    .unwrap_or_else(|e| panic!("{component}: {e}"));
    nums(&ev.outputs["n"][0])
}

fn one_err(component: &str, inputs: &str) -> String {
    match run(&format!(
        r#"{{"nodes":[{{"id":"n","component":"{component}","inputs":{inputs}}}]}}"#
    )) {
        Err(e) => e.to_string(),
        Ok(_) => panic!("{component} should have failed"),
    }
}

#[test]
fn list_components_aggregate() {
    assert_eq!(one("sum", r#"{"values":[1,2,3,4]}"#), vec![10.0]);
    assert_eq!(one("sum", r#"{"values":[]}"#), vec![0.0]);
    assert_eq!(one("length", r#"{"values":[5,5,5]}"#), vec![3.0]);
    assert_eq!(one("average", r#"{"values":[2,4,9]}"#), vec![5.0]);
    assert!(one_err("average", r#"{"values":[]}"#).contains("empty list"));
}

#[test]
fn a_single_number_is_a_list_of_one() {
    assert_eq!(one("sum", r#"{"values":7}"#), vec![7.0]);
    assert_eq!(one("length", r#"{"values":7}"#), vec![1.0]);
}

#[test]
fn reorder_components() {
    assert_eq!(one("reverse", r#"{"values":[1,2,3]}"#), vec![3.0, 2.0, 1.0]);
    assert_eq!(
        one("sort", r#"{"values":[3,-1,2,2]}"#),
        vec![-1.0, 2.0, 2.0, 3.0]
    );
}

#[test]
fn list_item_picks_wraps_and_errors() {
    assert_eq!(
        one("list_item", r#"{"values":[10,20,30],"index":1}"#),
        vec![20.0]
    );
    assert_eq!(
        one("list_item", r#"{"values":[10,20,30],"index":4}"#),
        vec![20.0]
    );
    assert_eq!(
        one("list_item", r#"{"values":[10,20,30],"index":-1}"#),
        vec![30.0]
    );
    let e = one_err(
        "list_item",
        r#"{"values":[10,20,30],"index":3,"wrap":false}"#,
    );
    assert!(e.contains("outside a list of 3"), "{e}");
    assert!(one_err("list_item", r#"{"values":[],"index":0}"#).contains("empty list"));
    assert!(one_err("list_item", r#"{"values":[1],"index":0.5}"#).contains("whole number"));
}

#[test]
fn shift_wraps_or_drops() {
    let v = r#""values":[1,2,3,4]"#;
    assert_eq!(
        one("shift", &format!(r#"{{{v},"offset":1}}"#)),
        vec![2.0, 3.0, 4.0, 1.0]
    );
    assert_eq!(
        one("shift", &format!(r#"{{{v},"offset":-1}}"#)),
        vec![4.0, 1.0, 2.0, 3.0]
    );
    assert_eq!(
        one("shift", &format!(r#"{{{v},"offset":5}}"#)),
        vec![2.0, 3.0, 4.0, 1.0]
    );
    assert_eq!(
        one("shift", &format!(r#"{{{v},"offset":1,"wrap":false}}"#)),
        vec![2.0, 3.0, 4.0]
    );
    assert_eq!(
        one("shift", &format!(r#"{{{v},"offset":-2,"wrap":false}}"#)),
        vec![1.0, 2.0]
    );
    assert_eq!(
        one("shift", &format!(r#"{{{v},"offset":10,"wrap":false}}"#)),
        Vec::<f64>::new()
    );
}

#[test]
fn branch_components_run_once_per_branch_and_keep_the_path() {
    let cat = standard_catalog();
    let sum = cat.get("sum").unwrap();
    let mut t = Tree::new();
    t.extend(&Path(vec![0]), [Value::Number(1.0), Value::Number(2.0)]);
    t.extend(&Path(vec![1]), [Value::Number(10.0)]);
    let out = apply(sum, &[t]).unwrap();
    let r = out[0].branches();
    assert_eq!(r[&Path(vec![0])], vec![Value::Number(3.0)]);
    assert_eq!(r[&Path(vec![1])], vec![Value::Number(10.0)]);
}

#[test]
fn an_item_input_of_a_branch_component_must_hold_one_item() {
    let e = one_err("list_item", r#"{"values":[1,2,3],"index":[0,1]}"#);
    assert!(e.contains("takes a single item but has 2"), "{e}");
}

#[test]
fn a_list_flows_into_a_branch_component_through_a_wire() {
    // range 0..10 in 5 steps = 6 numbers, sum = 30
    let ev = run(r#"{"nodes":[
        {"id":"r","component":"range","inputs":{"from":0,"to":10,"steps":5}},
        {"id":"s","component":"sum"}
    ],"wires":[{"from":"r.values","to":"s.values"}]}"#)
    .unwrap();
    assert_eq!(nums(&ev.outputs["s"][0]), vec![30.0]);
}

#[test]
fn new_math() {
    assert_eq!(one("power", r#"{"a":2,"b":10}"#), vec![1024.0]);
    assert_eq!(one("modulo", r#"{"a":7,"b":3}"#), vec![1.0]);
    assert_eq!(one("modulo", r#"{"a":-1,"b":3}"#), vec![2.0]);
    assert_eq!(one("minimum", r#"{"a":4,"b":9}"#), vec![4.0]);
    assert_eq!(one("maximum", r#"{"a":4,"b":9}"#), vec![9.0]);
    assert_eq!(one("negate", r#"{"a":5}"#), vec![-5.0]);
    assert_eq!(one("absolute", r#"{"a":-5}"#), vec![5.0]);
    assert!(one_err("modulo", r#"{"a":1,"b":0}"#).contains("modulo by zero"));
    assert!(one_err("power", r#"{"a":0,"b":-1}"#).contains("not a finite number"));
    assert!(one_err("multiply", r#"{"a":1e308,"b":10}"#).contains("not a finite number"));
}

#[test]
fn new_geometry() {
    let ev = run(r#"{"nodes":[
        {"id":"a","component":"construct_point","inputs":{"x":0,"y":0,"z":0}},
        {"id":"b","component":"construct_point","inputs":{"x":10,"y":0,"z":0}},
        {"id":"ln","component":"line"},
        {"id":"len","component":"line_length"},
        {"id":"div","component":"divide_line","inputs":{"segments":5}},
        {"id":"mid","component":"midpoint"},
        {"id":"lerp","component":"interpolate_point","inputs":{"t":0.25}},
        {"id":"mv","component":"move_point","inputs":{"dx":1,"dy":2,"dz":3}},
        {"id":"xyz","component":"deconstruct_point"}
    ],"wires":[
        {"from":"a.point","to":"ln.start"},{"from":"b.point","to":"ln.end"},
        {"from":"ln.line","to":"len.line"},{"from":"ln.line","to":"div.line"},
        {"from":"a.point","to":"mid.a"},{"from":"b.point","to":"mid.b"},
        {"from":"a.point","to":"lerp.a"},{"from":"b.point","to":"lerp.b"},
        {"from":"b.point","to":"mv.point"},
        {"from":"mv.point","to":"xyz.point"}
    ]}"#)
    .unwrap();
    assert_eq!(nums(&ev.outputs["len"][0]), vec![10.0]);
    assert_eq!(ev.outputs["div"][0].item_count(), 6);
    let pts: Vec<String> = ev.outputs["div"][0]
        .branches()
        .values()
        .flatten()
        .map(|v| v.to_string())
        .collect();
    assert_eq!(pts[0], "(0, 0, 0)");
    assert_eq!(pts[1], "(2, 0, 0)");
    assert_eq!(pts[5], "(10, 0, 0)");
    assert_eq!(
        ev.outputs["mid"][0].branches().values().next().unwrap()[0].to_string(),
        "(5, 0, 0)"
    );
    assert_eq!(
        ev.outputs["lerp"][0].branches().values().next().unwrap()[0].to_string(),
        "(2.5, 0, 0)"
    );
    assert_eq!(nums(&ev.outputs["xyz"][0]), vec![11.0]);
    assert_eq!(nums(&ev.outputs["xyz"][1]), vec![2.0]);
    assert_eq!(nums(&ev.outputs["xyz"][2]), vec![3.0]);
    assert!(
        one_err(
            "divide_line",
            r#"{"line":{"start":[0,0,0],"end":[1,0,0]},"segments":0}"#
        )
        .contains("from 1 to")
    );
}

#[test]
fn unknown_components_come_with_suggestions() {
    let e = run(r#"{"nodes":[{"id":"n","component":"rangee"}]}"#).unwrap_err();
    match &e {
        EvalError::UnknownComponent { suggestions, .. } => {
            assert_eq!(suggestions.first().map(String::as_str), Some("range"));
        }
        other => panic!("{other}"),
    }
    assert!(e.to_string().contains("Did you mean: range"), "{e}");
}
