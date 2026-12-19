//! Input checks found by a read-through: huge loops, wrong-plane curves, overflow and clearer messages.

use knotwork_components::standard_catalog;
use knotwork_core::{GraphFile, evaluate};
use serde_json::{Value as Json, json};

fn run(nodes: Json, wires: Json) -> Result<knotwork_core::Evaluation, String> {
    let g = GraphFile::from_json_str(&json!({"nodes": nodes, "wires": wires}).to_string()).unwrap();
    evaluate(&g, &standard_catalog()).map_err(|e| e.to_string())
}

#[test]
fn a_tiny_finger_is_refused_instead_of_running_forever() {
    let e = run(
        json!([{"id":"f","component":"finger_rectangle","inputs":{"width":40,"height":30,"finger":1e-9,"depth":3}}]),
        json!([]),
    )
    .unwrap_err();
    assert!(e.contains("too small for these panels"), "{e}");
}

#[test]
fn a_normal_finger_still_works() {
    run(
        json!([{"id":"f","component":"finger_rectangle","inputs":{"width":40,"height":30,"finger":8,"depth":3}}]),
        json!([]),
    )
    .unwrap();
}

#[test]
fn offset_refuses_a_curve_that_is_not_flat_in_xy() {
    // a quarter circle standing up in the XZ plane
    let e = run(
        json!([
            {"id":"c","component":"arc_curve","inputs":{"radius":5,"end_angle":90,"plane":1}},
            {"id":"o","component":"offset_curve","inputs":{"distance":1}}
        ]),
        json!([{"from":"c.curve","to":"o.curve"}]),
    )
    .unwrap_err();
    assert!(e.contains("lying flat in the XY plane"), "{e}");
}

#[test]
fn offset_still_works_on_a_flat_curve_at_any_height() {
    run(
        json!([
            {"id":"p","component":"construct_point","inputs":{"z":7}},
            {"id":"c","component":"arc_curve","inputs":{"radius":5,"end_angle":90}},
            {"id":"o","component":"offset_curve","inputs":{"distance":1}}
        ]),
        json!([{"from":"c.curve","to":"o.curve"}]),
    )
    .unwrap();
}

#[test]
fn a_series_that_overflows_is_refused() {
    let e = run(
        json!([{"id":"s","component":"series","inputs":{"start":0,"step":1e308,"count":1000}}]),
        json!([]),
    )
    .unwrap_err();
    assert!(e.contains("do not overflow"), "{e}");
}

#[test]
fn a_huge_count_says_it_is_too_large_not_that_it_is_not_whole() {
    let e = run(
        json!([{"id":"d","component":"divide_curve","inputs":{"count":5000000000.0}},
               {"id":"c","component":"arc_curve"}]),
        json!([{"from":"c.curve","to":"d.curve"}]),
    )
    .unwrap_err();
    assert!(e.contains("too large"), "{e}");
    let e = run(
        json!([{"id":"d","component":"divide_curve","inputs":{"count":2.5}},
               {"id":"c","component":"arc_curve"}]),
        json!([{"from":"c.curve","to":"d.curve"}]),
    )
    .unwrap_err();
    assert!(e.contains("must be a whole number"), "{e}");
}

#[test]
fn sorting_extreme_values_does_not_panic() {
    let ev = run(
        json!([{"id":"s","component":"sort","inputs":{"values":[1e308,-1e308,0,5]}}]),
        json!([]),
    )
    .unwrap();
    let out: Vec<f64> = ev.outputs["s"][0]
        .branches()
        .values()
        .flatten()
        .map(|v| v.to_json().as_f64().unwrap())
        .collect();
    assert_eq!(out, vec![-1e308, 0.0, 5.0, 1e308]);
}
