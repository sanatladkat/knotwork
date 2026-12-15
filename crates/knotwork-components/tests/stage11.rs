//! Lofted surfaces, checked against areas worked out by hand.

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
fn num(ev: &knotwork_core::Evaluation, id: &str) -> f64 {
    items(ev, id, 0)[0].as_f64().unwrap()
}

#[test]
fn ruled_strip_between_two_lines() {
    // two 10-long lines 5 apart: a flat strip of area 50
    let ev = run(
        json!([
            {"id":"a","component":"interpolate_curve","inputs":{"points":[[0,0,0],[10,0,0]],"degree":1}},
            {"id":"b","component":"interpolate_curve","inputs":{"points":[[0,5,0],[10,5,0]],"degree":1}},
            {"id":"m","component":"merge"},
            {"id":"l","component":"loft_curves"},
            {"id":"area","component":"surface_area"},
            {"id":"mid","component":"surface_point"}
        ]),
        json!([
            {"from":"a.curve","to":"m.a"},{"from":"b.curve","to":"m.b"},{"from":"m.values","to":"l.curves"},
            {"from":"l.surface","to":"area.surface"},{"from":"l.surface","to":"mid.surface"}
        ]),
    );
    let ev = ev.unwrap();
    assert!(
        (num(&ev, "area") - 50.0).abs() < 0.05,
        "{}",
        num(&ev, "area")
    );
    let p = items(&ev, "mid", 0)[0].clone();
    for (got, want) in p.as_array().unwrap().iter().zip([5.0, 2.5, 0.0]) {
        assert!((got.as_f64().unwrap() - want).abs() < 1e-9, "{p}");
    }
}

#[test]
fn lofted_circles_make_a_cylinder_and_a_cone_frustum() {
    // three radius-5 circles 5 apart in height: side area 2*pi*5*10
    let circle = |id: &str, r: f64, z: f64| json!({"id":id,"component":"arc_curve","inputs":{"center":[[0,0,z]],"radius":r,"start_angle":0,"end_angle":360}});
    let ev = run(
        json!([
            circle("c0", 5.0, 0.0), circle("c1", 5.0, 5.0), circle("c2", 5.0, 10.0),
            {"id":"m1","component":"merge"}, {"id":"m2","component":"merge"},
            {"id":"cyl","component":"loft_curves"},
            {"id":"cyl_area","component":"surface_area"},
            circle("f0", 5.0, 0.0), circle("f1", 3.0, 10.0),
            {"id":"mf","component":"merge"},
            {"id":"fr","component":"loft_curves"},
            {"id":"fr_area","component":"surface_area"}
        ]),
        json!([
            {"from":"c0.curve","to":"m1.a"},{"from":"c1.curve","to":"m1.b"},
            {"from":"m1.values","to":"m2.a"},{"from":"c2.curve","to":"m2.b"},{"from":"m2.values","to":"cyl.curves"},
            {"from":"cyl.surface","to":"cyl_area.surface"},
            {"from":"f0.curve","to":"mf.a"},{"from":"f1.curve","to":"mf.b"},{"from":"mf.values","to":"fr.curves"},
            {"from":"fr.surface","to":"fr_area.surface"}
        ]),
    )
    .unwrap();
    let want_cyl = 2.0 * PI * 5.0 * 10.0;
    assert!(
        (num(&ev, "cyl_area") / want_cyl - 1.0).abs() < 0.005,
        "{} vs {want_cyl}",
        num(&ev, "cyl_area")
    );
    // frustum: pi * (r1 + r2) * slant, slant = sqrt(10^2 + 2^2)
    let want_fr = PI * 8.0 * (104f64).sqrt();
    assert!(
        (num(&ev, "fr_area") / want_fr - 1.0).abs() < 0.005,
        "{} vs {want_fr}",
        num(&ev, "fr_area")
    );
}

#[test]
fn division_grid_and_bad_inputs() {
    let ev = run(
        json!([
            {"id":"a","component":"interpolate_curve","inputs":{"points":[[0,0,0],[10,0,0]],"degree":1}},
            {"id":"b","component":"interpolate_curve","inputs":{"points":[[0,5,0],[10,5,0]],"degree":1}},
            {"id":"m","component":"merge"},
            {"id":"l","component":"loft_curves"},
            {"id":"g","component":"divide_surface","inputs":{"u_count":2,"v_count":4}}
        ]),
        json!([
            {"from":"a.curve","to":"m.a"},{"from":"b.curve","to":"m.b"},{"from":"m.values","to":"l.curves"},
            {"from":"l.surface","to":"g.surface"}
        ]),
    )
    .unwrap();
    assert_eq!(items(&ev, "g", 0).len(), 15);
    let e = run(
        json!([{"id":"a","component":"interpolate_curve","inputs":{"points":[[0,0,0],[1,0,0]]}},{"id":"l","component":"loft_curves"}]),
        json!([{"from":"a.curve","to":"l.curves"}]),
    )
    .unwrap_err();
    assert!(e.contains("2 or more curves"), "{e}");
}
