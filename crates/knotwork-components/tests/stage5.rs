//! Vectors. Expected values are worked out by hand.

use knotwork_components::standard_catalog;
use knotwork_core::{EvalError, GraphFile, evaluate};
use serde_json::{Value as Json, json};

fn run(graph: Json) -> Result<knotwork_core::Evaluation, EvalError> {
    let g = GraphFile::from_json_str(&graph.to_string()).expect("test graph parses");
    evaluate(&g, &standard_catalog())
}

fn out(component: &str, inputs: Json) -> Vec<Json> {
    let ev = run(json!({"nodes":[{"id":"n","component":component,"inputs":inputs}]}))
        .unwrap_or_else(|e| panic!("{component}: {e}"));
    ev.outputs["n"][0]
        .branches()
        .values()
        .flatten()
        .map(|v| v.to_json())
        .collect()
}

fn fails(component: &str, inputs: Json) -> String {
    run(json!({"nodes":[{"id":"n","component":component,"inputs":inputs}]}))
        .expect_err("should fail")
        .to_string()
}

fn v(x: f64, y: f64, z: f64) -> Json {
    json!({"vector": [x, y, z]})
}

#[test]
fn vectors_are_written_unambiguously_and_accepted_loosely() {
    assert_eq!(
        out("vector", json!({"x":1,"y":2,"z":3})),
        [v(1.0, 2.0, 3.0)]
    );
    // both spellings are accepted where a vector is expected
    assert_eq!(
        out("vector_length", json!({"vector":[3,4,0]})),
        [json!(5.0)]
    );
    assert_eq!(
        out("vector_length", json!({"vector":{"vector":[3,4,0]}})),
        [json!(5.0)]
    );
    assert!(fails("vector_length", json!({"vector":[1,2]})).contains("vector needs 3 numbers"));
}

#[test]
fn vector_arithmetic() {
    let p = |a: f64, b: f64, c: f64| json!([a, b, c]);
    assert_eq!(
        out(
            "vector_between",
            json!({"from":p(1.0,1.0,1.0),"to":p(4.0,5.0,1.0)})
        ),
        [v(3.0, 4.0, 0.0)]
    );
    assert_eq!(
        out("vector_add", json!({"a":[1,2,3],"b":[10,20,30]})),
        [v(11.0, 22.0, 33.0)]
    );
    assert_eq!(
        out("vector_scale", json!({"vector":[1,-2,0],"factor":3})),
        [v(3.0, -6.0, 0.0)]
    );
    assert_eq!(
        out("vector_scale", json!({"vector":[1,-2,0],"factor":-1})),
        [v(-1.0, 2.0, -0.0)]
    );
    assert_eq!(
        out("vector_length", json!({"vector":[2,3,6]})),
        [json!(7.0)]
    );
    assert_eq!(
        out("unit_vector", json!({"vector":[0,0,5]})),
        [v(0.0, 0.0, 1.0)]
    );
    assert!(fails("unit_vector", json!({"vector":[0,0,0]})).contains("no direction"));
    assert_eq!(
        out("dot_product", json!({"a":[1,2,3],"b":[4,-5,6]})),
        [json!(12.0)]
    );
    assert_eq!(
        out("dot_product", json!({"a":[1,0,0],"b":[0,1,0]})),
        [json!(0.0)]
    );
}

#[test]
fn cross_product_follows_the_right_hand_rule() {
    assert_eq!(
        out("cross_product", json!({"a":[1,0,0],"b":[0,1,0]})),
        [v(0.0, 0.0, 1.0)]
    );
    assert_eq!(
        out("cross_product", json!({"a":[0,1,0],"b":[1,0,0]})),
        [v(0.0, 0.0, -1.0)]
    );
    assert_eq!(
        out("cross_product", json!({"a":[2,0,0],"b":[4,0,0]})),
        [v(0.0, 0.0, 0.0)]
    );
    // a x b = (2*6-3*5, 3*4-1*6, 1*5-2*4) = (-3, 6, -3)
    assert_eq!(
        out("cross_product", json!({"a":[1,2,3],"b":[4,5,6]})),
        [v(-3.0, 6.0, -3.0)]
    );
}

#[test]
fn moving_a_point_along_a_vector() {
    assert_eq!(
        out("move_by_vector", json!({"point":[1,1,1],"vector":[2,0,-1]})),
        [json!([3.0, 1.0, 0.0])]
    );
    let decon = out("deconstruct_vector", json!({"vector":[7,8,9]}));
    assert_eq!(decon, [json!(7.0)]); // first output only; see below for all three
}

/// Distance along a direction: unit vector times a length, then move. 5 units from the
/// origin toward (0, 3, 4) lands at (0, 3, 4): the direction already has length 5.
#[test]
fn vectors_compose() {
    let ev = run(json!({
        "nodes": [
            {"id":"dir","component":"vector_between","inputs":{"from":[0,0,0],"to":[0,6,8]}},
            {"id":"unit","component":"unit_vector"},
            {"id":"step","component":"vector_scale","inputs":{"factor":5}},
            {"id":"end","component":"move_by_vector","inputs":{"point":[0,0,0]}}
        ],
        "wires": [
            {"from":"dir.vector","to":"unit.vector"},
            {"from":"unit.vector","to":"step.vector"},
            {"from":"step.vector","to":"end.vector"}
        ]
    }))
    .unwrap();
    let got: Vec<Json> = ev.outputs["end"][0]
        .branches()
        .values()
        .flatten()
        .map(|x| x.to_json())
        .collect();
    assert_eq!(got, [json!([0.0, 3.0, 4.0])]);
}

#[test]
fn vectors_and_points_do_not_mix_on_wires() {
    let e = run(json!({
        "nodes":[{"id":"p","component":"construct_point"},{"id":"l","component":"vector_length"}],
        "wires":[{"from":"p.point","to":"l.vector"}]
    }))
    .expect_err("a point is not a vector");
    assert!(matches!(e, EvalError::TypeMismatch { .. }), "{e}");
}

#[test]
fn generic_list_components_carry_vectors() {
    // a list of two vectors, reversed: literals on generic ports use the explicit form
    let got = out(
        "reverse",
        json!({"values":[v(1.0,0.0,0.0), v(0.0,1.0,0.0)]}),
    );
    assert_eq!(got, [v(0.0, 1.0, 0.0), v(1.0, 0.0, 0.0)]);
}
