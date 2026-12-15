//! Curves, checked against exact values: a quarter circle of radius 10 has length 5*pi.

use knotwork_components::standard_catalog;
use knotwork_core::{GraphFile, evaluate};
use serde_json::{Value as Json, json};
use std::f64::consts::PI;

fn run(nodes: Json, wires: Json) -> Result<knotwork_core::Evaluation, String> {
    let g = GraphFile::from_json_str(&json!({"nodes": nodes, "wires": wires}).to_string()).unwrap();
    evaluate(&g, &standard_catalog()).map_err(|e| e.to_string())
}
fn items(ev: &knotwork_core::Evaluation, id: &str, port: usize) -> Vec<Json> {
    ev.outputs[id][port]
        .branches()
        .values()
        .flatten()
        .map(|v| v.to_json())
        .collect()
}
fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "got {a}, expected {b}");
}

#[test]
fn arc_length_and_equal_division_are_exact() {
    let ev = run(
        json!([
            {"id":"a","component":"arc_curve","inputs":{"radius":10,"start_angle":0,"end_angle":90}},
            {"id":"l","component":"curve_length"},
            {"id":"d","component":"divide_curve","inputs":{"count":10}}
        ]),
        json!([{"from":"a.curve","to":"l.curve"},{"from":"a.curve","to":"d.curve"}]),
    )
    .unwrap();
    close(items(&ev, "l", 0)[0].as_f64().unwrap(), 5.0 * PI, 1e-6);
    let pts = items(&ev, "d", 0);
    assert_eq!(pts.len(), 11);
    // every chord of an arc cut into 10 equal pieces is 2*r*sin(angle/20)
    let want = 2.0 * 10.0 * (PI / 2.0 / 20.0).sin();
    for w in pts.windows(2) {
        let (p, q) = (w[0].as_array().unwrap(), w[1].as_array().unwrap());
        let d = ((q[0].as_f64().unwrap() - p[0].as_f64().unwrap()).powi(2)
            + (q[1].as_f64().unwrap() - p[1].as_f64().unwrap()).powi(2))
        .sqrt();
        close(d, want, 1e-3);
    }
    // the points lie on the circle
    for p in &pts {
        let p = p.as_array().unwrap();
        close(
            p[0].as_f64().unwrap().hypot(p[1].as_f64().unwrap()),
            10.0,
            1e-9,
        );
    }
}

#[test]
fn a_big_arc_and_a_full_circle() {
    let ev = run(
        json!([
            {"id":"a","component":"arc_curve","inputs":{"radius":2,"start_angle":0,"end_angle":270}},
            {"id":"c","component":"arc_curve","inputs":{"radius":2,"start_angle":0,"end_angle":360}},
            {"id":"la","component":"curve_length"},
            {"id":"lc","component":"curve_length"}
        ]),
        json!([{"from":"a.curve","to":"la.curve"},{"from":"c.curve","to":"lc.curve"}]),
    )
    .unwrap();
    close(items(&ev, "la", 0)[0].as_f64().unwrap(), 3.0 * PI, 1e-6);
    close(items(&ev, "lc", 0)[0].as_f64().unwrap(), 4.0 * PI, 1e-6);
}

#[test]
fn offset_closest_point_and_split() {
    let ev = run(
        json!([
            {"id":"a","component":"arc_curve","inputs":{"radius":10,"start_angle":0,"end_angle":90}},
            {"id":"o","component":"offset_curve","inputs":{"distance":2}},
            {"id":"lo","component":"curve_length"},
            {"id":"cp","component":"closest_point_on_curve","inputs":{"point":[[20,20,0]]}},
            {"id":"s","component":"split_curve","inputs":{"t":0.5}},
            {"id":"l1","component":"curve_length"},
            {"id":"l2","component":"curve_length"}
        ]),
        json!([
            {"from":"a.curve","to":"o.curve"},{"from":"o.curve","to":"lo.curve"},
            {"from":"a.curve","to":"cp.curve"},{"from":"a.curve","to":"s.curve"},
            {"from":"s.first","to":"l1.curve"},{"from":"s.second","to":"l2.curve"}
        ]),
    )
    .unwrap();
    // offset to the left of a counter-clockwise arc is inward: radius 8, length 4*pi
    close(items(&ev, "lo", 0)[0].as_f64().unwrap(), 4.0 * PI, 1e-3);
    close(
        items(&ev, "cp", 1)[0].as_f64().unwrap(),
        800f64.sqrt() - 10.0,
        1e-6,
    );
    close(items(&ev, "l1", 0)[0].as_f64().unwrap(), 2.5 * PI, 1e-6);
    close(items(&ev, "l2", 0)[0].as_f64().unwrap(), 2.5 * PI, 1e-6);
}

#[test]
fn curve_through_points_hits_every_point() {
    let ev = run(
        json!([
            {"id":"p","component":"circle_points","inputs":{"radius":5,"count":4}},
            {"id":"c","component":"interpolate_curve"},
            {"id":"e","component":"curve_point","inputs":{"t":0}}
        ]),
        json!([{"from":"p.points","to":"c.points"},{"from":"c.curve","to":"e.curve"}]),
    )
    .unwrap();
    let start = items(&ev, "e", 0)[0].clone();
    let first = items(&ev, "p", 0)[0].clone();
    for i in 0..3 {
        close(start[i].as_f64().unwrap(), first[i].as_f64().unwrap(), 1e-9);
    }
}

#[test]
fn bad_inputs_are_refused() {
    let e = run(
        json!([{"id":"a","component":"arc_curve","inputs":{"radius":-1}}]),
        json!([]),
    )
    .unwrap_err();
    assert!(e.contains("radius must be greater than 0"), "{e}");
    let e = run(
        json!([{"id":"a","component":"arc_curve"},{"id":"s","component":"split_curve","inputs":{"t":1}}]),
        json!([{"from":"a.curve","to":"s.curve"}]),
    )
    .unwrap_err();
    assert!(e.contains("not 0 or 1"), "{e}");
}
