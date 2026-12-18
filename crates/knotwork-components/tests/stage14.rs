//! Curves as outlines for extrude and revolve, checked against hand-worked values.

use knotwork_components::standard_catalog;
use knotwork_core::{GraphFile, evaluate};
use serde_json::{Value as Json, json};
use std::f64::consts::PI;

fn run(nodes: Json, wires: Json) -> Result<knotwork_core::Evaluation, String> {
    let g = GraphFile::from_json_str(&json!({"nodes": nodes, "wires": wires}).to_string()).unwrap();
    evaluate(&g, &standard_catalog()).map_err(|e| e.to_string())
}

fn num_at(ev: &knotwork_core::Evaluation, id: &str, port: usize) -> f64 {
    ev.outputs[id][port].branches().values().next().unwrap()[0]
        .to_json()
        .as_f64()
        .unwrap()
}

fn circle_disc(count: u32) -> knotwork_core::Evaluation {
    run(
        json!([
            {"id":"c","component":"arc_curve","inputs":{"radius":5,"end_angle":360}},
            {"id":"o","component":"curve_outline","inputs":{"count":count}},
            {"id":"e","component":"solid_extrude","inputs":{"height":10}},
            {"id":"v","component":"solid_volume"}
        ]),
        json!([
            {"from":"c.curve","to":"o.curve"},
            {"from":"o.outline","to":"e.outline"},
            {"from":"e.solid","to":"v.solid"}
        ]),
    )
    .unwrap()
}

#[test]
fn an_extruded_circle_is_a_disc() {
    // pi * 25 * 10, with 96 flat facets it is 0.07% under
    let v = num_at(&circle_disc(96), "v", 0);
    let want = PI * 25.0 * 10.0;
    assert!((v - want).abs() / want < 0.001, "got {v}, expected {want}");
}

#[test]
fn a_regular_polygon_outline_has_the_exact_polygon_area() {
    // 8 points on a circle of radius 5: area = 8/2 * 25 * sin(45 degrees), times height 10
    let v = num_at(&circle_disc(8), "v", 0);
    let want = 4.0 * 25.0 * (PI / 4.0).sin() * 10.0;
    assert!((v - want).abs() < 0.05, "got {v}, expected {want}");
}

#[test]
fn closed_curves_give_count_points_and_open_ones_count_plus_one() {
    let closed = circle_disc(12);
    assert_eq!(closed.outputs["o"][0].item_count(), 12);
    let open = run(
        json!([
            {"id":"c","component":"arc_curve","inputs":{"radius":5,"end_angle":180}},
            {"id":"o","component":"curve_outline","inputs":{"count":12}}
        ]),
        json!([{"from":"c.curve","to":"o.curve"}]),
    )
    .unwrap();
    assert_eq!(open.outputs["o"][0].item_count(), 13);
}

#[test]
fn a_revolved_curve_profile_is_a_cylinder() {
    // a straight-segment curve around a 5 x 10 rectangle in the XZ plane
    let pts = [[0., 0.], [5., 0.], [5., 10.], [0., 10.]];
    let mut nodes = vec![];
    let mut wires = vec![];
    for (i, p) in pts.iter().enumerate() {
        nodes.push(json!({"id":format!("p{i}"),"component":"construct_point","inputs":{"x":p[0],"z":p[1]}}));
    }
    nodes.push(json!({"id":"m1","component":"merge"}));
    wires.push(json!({"from":"p0.point","to":"m1.a"}));
    wires.push(json!({"from":"p1.point","to":"m1.b"}));
    for i in 2..4 {
        nodes.push(json!({"id":format!("m{i}"),"component":"merge"}));
        wires.push(json!({"from":format!("m{}.values", i - 1),"to":format!("m{i}.a")}));
        wires.push(json!({"from":format!("p{i}.point"),"to":format!("m{i}.b")}));
    }
    nodes.push(json!({"id":"c","component":"interpolate_curve","inputs":{"degree":1}}));
    nodes.push(json!({"id":"o","component":"curve_outline","inputs":{"count":400}}));
    nodes.push(json!({"id":"r","component":"solid_revolve"}));
    nodes.push(json!({"id":"v","component":"solid_volume"}));
    wires.push(json!({"from":"m3.values","to":"c.points"}));
    wires.push(json!({"from":"c.curve","to":"o.curve"}));
    wires.push(json!({"from":"o.outline","to":"r.outline"}));
    wires.push(json!({"from":"r.solid","to":"v.solid"}));
    let ev = run(json!(nodes), json!(wires)).unwrap();
    let v = num_at(&ev, "v", 0);
    let want = PI * 25.0 * 10.0;
    assert!((v - want).abs() / want < 0.01, "got {v}, expected {want}");
}

#[test]
fn bad_counts_are_refused() {
    let e = run(
        json!([
            {"id":"c","component":"arc_curve","inputs":{"end_angle":360}},
            {"id":"o","component":"curve_outline","inputs":{"count":2}}
        ]),
        json!([{"from":"c.curve","to":"o.curve"}]),
    )
    .unwrap_err();
    assert!(e.contains("from 3 to 2000"), "{e}");
}
