//! Arcs in the XZ and YZ planes, so a round profile can be revolved.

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

fn spun_arc(arc: Json, count: u32) -> f64 {
    let ev = run(
        json!([
            {"id":"c","component":"arc_curve","inputs":arc},
            {"id":"o","component":"curve_outline","inputs":{"count":count}},
            {"id":"r","component":"solid_revolve"},
            {"id":"v","component":"solid_volume"}
        ]),
        json!([
            {"from":"c.curve","to":"o.curve"},
            {"from":"o.outline","to":"r.outline"},
            {"from":"r.solid","to":"v.solid"}
        ]),
    )
    .unwrap();
    num_at(&ev, "v", 0)
}

#[test]
fn a_half_circle_in_xz_spun_round_is_a_ball() {
    // radius 5 from -90 to 90 degrees: 4/3 * pi * 125
    let v = spun_arc(
        json!({"radius":5,"start_angle":-90,"end_angle":90,"plane":1}),
        200,
    );
    let want = 4.0 / 3.0 * PI * 125.0;
    assert!((v - want).abs() / want < 0.003, "got {v}, expected {want}");
}

#[test]
fn a_circle_off_the_axis_spun_round_is_a_torus() {
    // major radius 12, minor 3: 2 * pi^2 * 12 * 9
    let v = spun_arc(
        json!({"center":[12,0,0],"radius":3,"end_angle":360,"plane":1}),
        96,
    );
    let want = 2.0 * PI * PI * 12.0 * 9.0;
    assert!((v - want).abs() / want < 0.005, "got {v}, expected {want}");
}

#[test]
fn arcs_keep_their_length_in_every_plane() {
    for plane in 0..3 {
        let ev = run(
            json!([
                {"id":"c","component":"arc_curve","inputs":{"radius":5,"end_angle":90,"plane":plane}},
                {"id":"l","component":"curve_length"}
            ]),
            json!([{"from":"c.curve","to":"l.curve"}]),
        )
        .unwrap();
        assert!(
            (num_at(&ev, "l", 0) - 2.5 * PI).abs() < 1e-9,
            "plane {plane}"
        );
    }
}

#[test]
fn the_plane_decides_which_axes_the_arc_uses() {
    // the end of a quarter arc from 0 to 90 degrees, radius 5, at t = 1
    let end = |plane: i32| {
        let ev = run(
            json!([
                {"id":"c","component":"arc_curve","inputs":{"radius":5,"end_angle":90,"plane":plane}},
                {"id":"p","component":"curve_point","inputs":{"t":1}}
            ]),
            json!([{"from":"c.curve","to":"p.curve"}]),
        )
        .unwrap();
        let j = ev.outputs["p"][0].branches().values().next().unwrap()[0].to_json();
        j.as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect::<Vec<_>>()
    };
    let near = |a: Vec<f64>, b: [f64; 3]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-9);
    assert!(near(end(0), [0., 5., 0.]));
    assert!(near(end(1), [0., 0., 5.]));
    assert!(near(end(2), [0., 0., 5.]));
}

#[test]
fn xz_and_yz_arcs_start_on_different_axes() {
    let start = |plane: i32| {
        let ev = run(
            json!([
                {"id":"c","component":"arc_curve","inputs":{"radius":5,"end_angle":90,"plane":plane}},
                {"id":"p","component":"curve_point","inputs":{"t":0}}
            ]),
            json!([{"from":"c.curve","to":"p.curve"}]),
        )
        .unwrap();
        let j = ev.outputs["p"][0].branches().values().next().unwrap()[0].to_json();
        j.as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect::<Vec<_>>()
    };
    let near = |a: Vec<f64>, b: [f64; 3]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-9);
    assert!(near(start(0), [5., 0., 0.]));
    assert!(near(start(1), [5., 0., 0.]));
    assert!(near(start(2), [0., 5., 0.]));
}

#[test]
fn a_bad_plane_is_refused() {
    let e = run(
        json!([{"id":"c","component":"arc_curve","inputs":{"plane":3}}]),
        json!([]),
    )
    .unwrap_err();
    assert!(e.contains("plane must be 0 (XY), 1 (XZ) or 2 (YZ)"), "{e}");
}
