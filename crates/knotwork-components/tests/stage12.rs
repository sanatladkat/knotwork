//! Extrude and revolve, checked against volumes worked out by hand.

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

/// Nodes and wires that turn corner coordinates into one point list at `merge` node `out`,
/// then feed it to `target.outline`. Corners are (x, y, z).
fn outline(corners: &[[f64; 3]], target: &str) -> (Vec<Json>, Vec<Json>) {
    let mut nodes = vec![];
    let mut wires = vec![];
    for (i, c) in corners.iter().enumerate() {
        nodes.push(
            json!({"id": format!("p{i}"), "component": "construct_point",
            "inputs": {"x": c[0], "y": c[1], "z": c[2]}}),
        );
    }
    let mut last = "p0".to_string();
    let mut last_port = "point";
    for i in 1..corners.len() {
        let m = format!("m{i}");
        nodes.push(json!({"id": m, "component": "merge"}));
        wires.push(json!({"from": format!("{last}.{last_port}"), "to": format!("{m}.a")}));
        wires.push(json!({"from": format!("p{i}.point"), "to": format!("{m}.b")}));
        last = m;
        last_port = "values";
    }
    wires.push(json!({"from": format!("{last}.values"), "to": format!("{target}.outline")}));
    (nodes, wires)
}

fn volume_of(kind: &str, corners: &[[f64; 3]], extra: Json) -> Result<(f64, f64), String> {
    let (mut nodes, mut wires) = outline(corners, "s");
    nodes.push(json!({"id": "s", "component": kind, "inputs": extra}));
    nodes.push(json!({"id": "v", "component": "solid_volume"}));
    wires.push(json!({"from": "s.solid", "to": "v.solid"}));
    let ev = run(json!(nodes), json!(wires))?;
    Ok((first_num(&ev, "v", 0), first_num(&ev, "v", 1)))
}

#[test]
fn extruded_rectangle_is_a_box() {
    let rect = [[0., 0., 0.], [30., 0., 0.], [30., 20., 0.], [0., 20., 0.]];
    let (v, a) = volume_of("solid_extrude", &rect, json!({"height": 10})).unwrap();
    close(v, 6000.0, 0.01);
    close(a, 2.0 * (600.0 + 300.0 + 200.0), 0.05);
}

#[test]
fn extruded_l_shape() {
    // 20 x 20 square with a 10 x 10 corner removed: area 300, height 5
    let l = [
        [0., 0., 0.],
        [20., 0., 0.],
        [20., 10., 0.],
        [10., 10., 0.],
        [10., 20., 0.],
        [0., 20., 0.],
    ];
    let (v, _) = volume_of("solid_extrude", &l, json!({"height": 5})).unwrap();
    close(v, 1500.0, 0.01);
}

#[test]
fn extrude_works_whichever_way_the_outline_runs() {
    let cw = [[0., 0., 0.], [0., 20., 0.], [30., 20., 0.], [30., 0., 0.]];
    let (v, _) = volume_of("solid_extrude", &cw, json!({"height": 10})).unwrap();
    close(v, 6000.0, 0.01);
}

#[test]
fn revolved_rectangle_is_a_cylinder() {
    let r = [[0., 0., 0.], [5., 0., 0.], [5., 0., 10.], [0., 0., 10.]];
    let (v, _) = volume_of("solid_revolve", &r, json!({"degrees": 360})).unwrap();
    close(v, PI * 25.0 * 10.0, 0.5);
}

#[test]
fn revolved_off_axis_rectangle_is_a_tube() {
    // x from 3 to 5, z from 0 to 10: pi * (25 - 9) * 10
    let r = [[3., 0., 0.], [5., 0., 0.], [5., 0., 10.], [3., 0., 10.]];
    let (v, _) = volume_of("solid_revolve", &r, json!({"degrees": 360})).unwrap();
    close(v, PI * 16.0 * 10.0, 0.5);
}

#[test]
fn half_turn_is_half_the_volume() {
    let r = [[3., 0., 0.], [5., 0., 0.], [5., 0., 10.], [3., 0., 10.]];
    let (v, _) = volume_of("solid_revolve", &r, json!({"degrees": 180})).unwrap();
    close(v, PI * 16.0 * 10.0 / 2.0, 0.5);
}

#[test]
fn bad_inputs_are_refused_with_a_reason() {
    let r = [[0., 0., 0.], [5., 0., 0.], [5., 0., 10.]];
    let tri = [[0., 0., 0.], [5., 0., 0.], [5., 5., 0.]];
    let e = volume_of("solid_extrude", &tri, json!({"height": -1})).unwrap_err();
    assert!(e.contains("greater than 0"), "{e}");
    let e = volume_of("solid_revolve", &r, json!({"degrees": 400})).unwrap_err();
    assert!(e.contains("at most 360"), "{e}");
    let neg = [[-1., 0., 0.], [5., 0., 0.], [5., 0., 10.]];
    let e = volume_of("solid_revolve", &neg, json!({})).unwrap_err();
    assert!(e.contains("x can't be negative"), "{e}");
    let two = [[0., 0., 0.], [5., 0., 0.]];
    let e = volume_of("solid_extrude", &two, json!({})).unwrap_err();
    assert!(e.contains("3 or more"), "{e}");
    let line = [[0., 0., 0.], [5., 0., 0.], [10., 0., 0.]];
    let e = volume_of("solid_extrude", &line, json!({})).unwrap_err();
    assert!(e.contains("encloses no area"), "{e}");
}
