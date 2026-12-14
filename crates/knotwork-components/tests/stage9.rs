//! Solids, checked against volumes worked out by hand.

use knotwork_components::standard_catalog;
use knotwork_core::{GraphFile, evaluate};
use serde_json::{Value as Json, json};
use std::f64::consts::PI;

fn run(nodes: Json, wires: Json) -> Result<knotwork_core::Evaluation, String> {
    let g = GraphFile::from_json_str(&json!({"nodes": nodes, "wires": wires}).to_string()).unwrap();
    evaluate(&g, &standard_catalog()).map_err(|e| e.to_string())
}

fn first_num(ev: &knotwork_core::Evaluation, id: &str, port: usize) -> f64 {
    ev.outputs[id][port].branches().values().next().unwrap()[0]
        .to_json()
        .as_f64()
        .unwrap()
}

fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "got {a}, expected {b}");
}

#[test]
fn box_with_a_hole_has_the_hand_worked_volume() {
    // 30 x 20 x 10 block minus a radius-5 cylinder through it: 6000 - pi*25*10
    let ev = run(
        json!([
            {"id":"b","component":"solid_box","inputs":{"x":30,"y":20,"z":10}},
            {"id":"c","component":"solid_cylinder","inputs":{"radius":5,"height":14}},
            {"id":"m","component":"solid_move","inputs":{"by":{"vector":[15,10,-2]}}},
            {"id":"d","component":"solid_difference"},
            {"id":"v","component":"solid_volume"}
        ]),
        json!([
            {"from":"c.solid","to":"m.solid"},
            {"from":"b.solid","to":"d.a"},
            {"from":"m.solid","to":"d.b"},
            {"from":"d.solid","to":"v.solid"}
        ]),
    )
    .unwrap();
    close(first_num(&ev, "v", 0), 6000.0 - PI * 25.0 * 10.0, 0.01);
}

#[test]
fn union_of_overlapping_blocks() {
    // two 30x20x10 blocks, the second moved 25 along X: overlap is 5x20x10 = 1000
    let ev = run(
        json!([
            {"id":"a","component":"solid_box","inputs":{"x":30,"y":20,"z":10}},
            {"id":"b","component":"solid_box","inputs":{"x":30,"y":20,"z":10}},
            {"id":"m","component":"solid_move","inputs":{"by":{"vector":[25,0,0]}}},
            {"id":"u","component":"solid_union"},
            {"id":"v","component":"solid_volume"}
        ]),
        json!([
            {"from":"b.solid","to":"m.solid"},
            {"from":"a.solid","to":"u.a"},
            {"from":"m.solid","to":"u.b"},
            {"from":"u.solid","to":"v.solid"}
        ]),
    )
    .unwrap();
    close(first_num(&ev, "v", 0), 11000.0, 0.01);
}

#[test]
fn bounds_and_sphere_volume() {
    let ev = run(
        json!([
            {"id":"b","component":"solid_box","inputs":{"x":3,"y":4,"z":5}},
            {"id":"bb","component":"solid_bounds"},
            {"id":"s","component":"solid_sphere","inputs":{"radius":4}},
            {"id":"v","component":"solid_volume"}
        ]),
        json!([{"from":"b.solid","to":"bb.solid"},{"from":"s.solid","to":"v.solid"}]),
    )
    .unwrap();
    let max = ev.outputs["bb"][1].branches().values().next().unwrap()[0].to_json();
    assert_eq!(max, json!([3.0, 4.0, 5.0]));
    close(first_num(&ev, "v", 0), 4.0 / 3.0 * PI * 64.0, 0.5);
}

#[test]
fn bad_sizes_are_refused_with_a_clear_message() {
    let e = run(
        json!([{"id":"b","component":"solid_box","inputs":{"x":0,"y":4,"z":5}}]),
        json!([]),
    )
    .unwrap_err();
    assert!(e.contains("x must be greater than 0"), "{e}");
}

#[test]
fn a_solid_cannot_be_typed_as_a_literal() {
    let e = run(
        json!([{"id":"m","component":"solid_move","inputs":{"solid":"box","by":{"vector":[1,0,0]}}}]),
        json!([]),
    )
    .unwrap_err();
    assert!(e.contains("solid"), "{e}");
}
