//! Generic ports, the new list components and logic.

use knotwork_components::standard_catalog;
use knotwork_core::{EvalError, GraphFile, Tree, Value, evaluate};

fn run(json: &str) -> Result<knotwork_core::Evaluation, EvalError> {
    let g = GraphFile::from_json_str(json).expect("test graph parses");
    evaluate(&g, &standard_catalog())
}

fn strings(t: &Tree) -> Vec<String> {
    t.branches()
        .values()
        .flatten()
        .map(|v| v.to_string())
        .collect()
}

fn one(component: &str, inputs: &str) -> Vec<String> {
    let ev = run(&format!(
        r#"{{"nodes":[{{"id":"n","component":"{component}","inputs":{inputs}}}]}}"#
    ))
    .unwrap_or_else(|e| panic!("{component}: {e}"));
    strings(&ev.outputs["n"][0])
}

fn one_err(component: &str, inputs: &str) -> EvalError {
    run(&format!(
        r#"{{"nodes":[{{"id":"n","component":"{component}","inputs":{inputs}}}]}}"#
    ))
    .expect_err("should fail")
}

#[test]
fn list_components_work_on_any_type() {
    // numbers
    assert_eq!(one("reverse", r#"{"values":[1,2,3]}"#), ["3", "2", "1"]);
    // text
    assert_eq!(
        one("reverse", r#"{"values":["a","b"]}"#),
        ["\"b\"", "\"a\""]
    );
    // bools
    assert_eq!(
        one("reverse", r#"{"values":[true,false]}"#),
        ["false", "true"]
    );
    // points: on a generic port a point is written as an array of three numbers inside a list
    assert_eq!(
        one("reverse", r#"{"values":[[0,0,0],[1,2,3]]}"#),
        ["(1, 2, 3)", "(0, 0, 0)"]
    );
    assert_eq!(
        one("list_item", r#"{"values":[[0,0,0],[1,2,3]],"index":1}"#),
        ["(1, 2, 3)"]
    );
    assert_eq!(
        one("shift", r#"{"values":["a","b","c"],"offset":1}"#),
        ["\"b\"", "\"c\"", "\"a\""]
    );
    assert_eq!(one("length", r#"{"values":["a","b","c"]}"#), ["3"]);
}

#[test]
fn on_a_generic_port_a_flat_triple_is_a_list_of_numbers_not_a_point() {
    assert_eq!(one("length", r#"{"values":[1,2,3]}"#), ["3"]);
    // ...and a single point needs the extra brackets.
    assert_eq!(one("length", r#"{"values":[[1,2,3]]}"#), ["1"]);
}

#[test]
fn generic_outputs_carry_their_type_through_wires() {
    // reverse of points feeds distance, which needs points: the type flows through.
    let ev = run(r#"{"nodes":[
        {"id":"pts","component":"reverse","inputs":{"values":[[0,0,0],[3,4,0]]}},
        {"id":"o","component":"construct_point"},
        {"id":"d","component":"distance"}
    ],"wires":[
        {"from":"pts.values","to":"d.a"},{"from":"o.point","to":"d.b"}
    ]}"#)
    .unwrap();
    assert_eq!(strings(&ev.outputs["d"][0]), ["5", "0"]);
}

#[test]
fn a_generic_output_cannot_feed_the_wrong_fixed_type() {
    // reverse of numbers produces numbers; distance wants points.
    let e = run(r#"{"nodes":[
        {"id":"r","component":"reverse","inputs":{"values":[1,2]}},
        {"id":"d","component":"distance","inputs":{"b":[0,0,0]}}
    ],"wires":[{"from":"r.values","to":"d.a"}]}"#)
    .unwrap_err();
    match e {
        EvalError::TypeMismatch { from, to, .. } => {
            assert_eq!(from.name(), "number");
            assert_eq!(to.name(), "point");
        }
        other => panic!("{other}"),
    }
}

#[test]
fn generic_ports_of_one_component_must_agree() {
    let e = run(r#"{"nodes":[
        {"id":"m","component":"merge","inputs":{"a":[1,2],"b":["x"]}}
    ]}"#)
    .unwrap_err();
    assert!(matches!(e, EvalError::GenericConflict { .. }), "{e}");
    assert!(e.to_string().contains("must be the same type"), "{e}");
    let e = one_err("equals", r#"{"a":1,"b":"one"}"#);
    assert!(matches!(e, EvalError::GenericConflict { .. }), "{e}");
}

#[test]
fn an_unwired_generic_input_is_reported_as_missing_not_as_a_type_puzzle() {
    let e = run(r#"{"nodes":[{"id":"r","component":"reverse"}]}"#).unwrap_err();
    assert!(
        matches!(&e, EvalError::MissingInput { port, .. } if port == "values"),
        "{e}"
    );
}

#[test]
fn an_empty_literal_list_has_no_type() {
    let e = one_err("reverse", r#"{"values":[]}"#);
    assert!(matches!(e, EvalError::BadLiteral { .. }), "{e}");
    assert!(e.to_string().contains("empty list"), "{e}");
}

#[test]
fn merge_take_repeat_and_cull() {
    assert_eq!(one("merge", r#"{"a":[1,2],"b":[3]}"#), ["1", "2", "3"]);
    assert_eq!(one("take", r#"{"values":[1,2,3,4],"count":2}"#), ["1", "2"]);
    assert_eq!(one("take", r#"{"values":[1,2],"count":9}"#), ["1", "2"]);
    assert!(matches!(
        one_err("take", r#"{"values":[1,2],"count":-1}"#),
        EvalError::Component { .. }
    ));
    assert_eq!(
        one("repeat", r#"{"data":"ab","count":3}"#),
        ["\"ab\"", "\"ab\"", "\"ab\""]
    );
    assert_eq!(
        one("repeat", r#"{"data":7,"count":0}"#),
        Vec::<String>::new()
    );
    assert_eq!(
        one(
            "cull_pattern",
            r#"{"values":[1,2,3,4,5],"pattern":[true,false]}"#
        ),
        ["1", "3", "5"]
    );
    match one_err("cull_pattern", r#"{"values":[1],"pattern":[]}"#) {
        EvalError::Component { message, .. } => {
            assert!(message.contains("the pattern is empty"), "{message}")
        }
        other => panic!("{other}"),
    }
}

#[test]
fn comparison_and_logic() {
    assert_eq!(one("larger_than", r#"{"a":3,"b":2}"#), ["true"]);
    assert_eq!(one("larger_than", r#"{"a":2,"b":2}"#), ["false"]);
    assert_eq!(one("smaller_than", r#"{"a":1,"b":2}"#), ["true"]);
    assert_eq!(one("equals", r#"{"a":[[1,2,3]],"b":[[1,2,3]]}"#), ["true"]);
    assert_eq!(one("equals", r#"{"a":"x","b":"y"}"#), ["false"]);
    assert_eq!(one("and", r#"{"a":true,"b":false}"#), ["false"]);
    assert_eq!(one("or", r#"{"a":true,"b":false}"#), ["true"]);
    assert_eq!(one("not", r#"{"a":true}"#), ["false"]);
    // identities: unwired inputs do not change the answer
    assert_eq!(one("and", r#"{"a":true}"#), ["true"]);
    assert_eq!(one("or", r#"{"a":false}"#), ["false"]);
}

#[test]
fn if_chooses_per_item_and_keeps_the_type() {
    // condition list of 3 against two points: shorter lists repeat their last item
    let ev = run(r#"{"nodes":[
        {"id":"c","component":"if","inputs":{
            "condition":[true,false,true],
            "when_true":[[1,1,1]],
            "when_false":[[9,9,9]]
        }}
    ]}"#)
    .unwrap();
    assert_eq!(
        strings(&ev.outputs["c"][0]),
        ["(1, 1, 1)", "(9, 9, 9)", "(1, 1, 1)"]
    );
}

#[test]
fn a_comparison_can_drive_a_list_filter() {
    // keep the numbers larger than 2 from 0..4
    let ev = run(r#"{"nodes":[
        {"id":"xs","component":"series","inputs":{"count":5}},
        {"id":"gt","component":"larger_than","inputs":{"b":2}},
        {"id":"keep","component":"cull_pattern"}
    ],"wires":[
        {"from":"xs.series","to":"gt.a"},
        {"from":"xs.series","to":"keep.values"},
        {"from":"gt.result","to":"keep.pattern"}
    ]}"#)
    .unwrap();
    assert_eq!(strings(&ev.outputs["keep"][0]), ["3", "4"]);
}

#[test]
fn bad_generic_data_is_caught_at_run_time_too() {
    // Calling apply directly with mixed types bypasses graph validation; the engine still refuses.
    let cat = standard_catalog();
    let comp = cat.get("merge").unwrap();
    let a = Tree::from_list(vec![Value::Number(1.0)]);
    let b = Tree::from_list(vec![Value::Text("x".into())]);
    let err = knotwork_core::apply(comp, &[a, b]).unwrap_err();
    assert!(err.contains("mix number and text"), "{err}");
}

#[test]
fn picking_from_an_empty_list_that_arrives_on_a_wire_is_a_run_time_error() {
    let e = run(r#"{"nodes":[
        {"id":"none","component":"series","inputs":{"count":0}},
        {"id":"pick","component":"list_item"}
    ],"wires":[{"from":"none.series","to":"pick.values"}]}"#)
    .unwrap_err();
    match e {
        EvalError::Component { node, message } => {
            assert_eq!(node, "pick");
            assert!(
                message.contains("cannot pick from an empty list"),
                "{message}"
            );
        }
        other => panic!("{other}"),
    }
}
