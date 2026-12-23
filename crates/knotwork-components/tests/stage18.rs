//! Rounding, inverse trigonometry, statistics, polygon area and centroid, vector angle and sub list,
//! checked against hand-worked values.

use knotwork_components::standard_catalog;
use knotwork_core::{GraphFile, evaluate};
use serde_json::{Value as Json, json};
use std::f64::consts::PI;

fn run(component: &str, inputs: Json) -> Result<Json, String> {
    let g = GraphFile::from_json_str(
        &json!({"nodes": [{"id":"n","component":component,"inputs":inputs}], "wires": []})
            .to_string(),
    )
    .unwrap();
    let ev = evaluate(&g, &standard_catalog()).map_err(|e| e.to_string())?;
    let items: Vec<Json> = ev.outputs["n"][0]
        .branches()
        .values()
        .flatten()
        .map(|v| v.to_json())
        .collect();
    Ok(if items.len() == 1 {
        items[0].clone()
    } else {
        Json::Array(items)
    })
}

fn num(component: &str, inputs: Json) -> f64 {
    run(component, inputs).unwrap().as_f64().unwrap()
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} vs {b}");
}

#[test]
fn rounding_goes_the_documented_way() {
    close(num("round", json!({"a": 2.5})), 3.0);
    close(num("round", json!({"a": -2.5})), -3.0);
    close(num("round", json!({"a": 2.4})), 2.0);
    close(num("floor", json!({"a": 2.9})), 2.0);
    close(num("floor", json!({"a": -2.1})), -3.0);
    close(num("ceiling", json!({"a": 2.1})), 3.0);
    close(num("ceiling", json!({"a": -2.9})), -2.0);
    close(num("round", json!({"a": 0})), 0.0);
}

#[test]
fn inverse_trigonometry_matches_known_values() {
    close(num("arcsine", json!({"a": 1})), PI / 2.0);
    close(num("arccosine", json!({"a": 1})), 0.0);
    close(num("arccosine", json!({"a": -1})), PI);
    close(num("arctangent2", json!({"y": 1, "x": 1})), PI / 4.0);
    close(num("arctangent2", json!({"y": 1, "x": -1})), 3.0 * PI / 4.0);
    close(num("arctangent2", json!({"y": -1, "x": 0})), -PI / 2.0);
}

#[test]
fn inverse_trigonometry_names_the_allowed_range() {
    let e = run("arcsine", json!({"a": 2})).unwrap_err();
    assert!(e.contains("-1 to 1") && e.contains('2'), "{e}");
    assert!(
        run("arccosine", json!({"a": -1.5}))
            .unwrap_err()
            .contains("-1 to 1")
    );
    assert!(
        run("arctangent2", json!({"y": 0, "x": 0}))
            .unwrap_err()
            .contains("no direction")
    );
}

#[test]
fn median_and_standard_deviation() {
    close(num("median", json!({"values": [5, 1, 3]})), 3.0);
    close(num("median", json!({"values": [4, 1, 3, 2]})), 2.5);
    close(num("median", json!({"values": [7]})), 7.0);
    close(num("median", json!({"values": [-3, -1, -2]})), -2.0);
    close(
        num(
            "standard_deviation",
            json!({"values": [2, 4, 4, 4, 5, 5, 7, 9]}),
        ),
        2.0,
    );
    close(num("standard_deviation", json!({"values": [6]})), 0.0);
    assert!(
        run("median", json!({"values": []}))
            .unwrap_err()
            .contains("empty")
    );
    assert!(
        run("standard_deviation", json!({"values": []}))
            .unwrap_err()
            .contains("empty")
    );
}

#[test]
fn polygon_area_and_centroid() {
    let square = json!([[0, 0, 0], [10, 0, 0], [10, 10, 0], [0, 10, 0]]);
    close(num("polygon_area", json!({"points": square})), 100.0);
    let c = run("polygon_centroid", json!({"points": square})).unwrap();
    close(c[0].as_f64().unwrap(), 5.0);
    close(c[1].as_f64().unwrap(), 5.0);
    let tri = json!([[0, 0, 0], [6, 0, 0], [0, 3, 0]]);
    close(num("polygon_area", json!({"points": tri})), 9.0);
    let c = run("polygon_centroid", json!({"points": tri})).unwrap();
    close(c[0].as_f64().unwrap(), 2.0);
    close(c[1].as_f64().unwrap(), 1.0);
    // clockwise gives the same positive area and the same centroid
    let cw = json!([[0, 10, 0], [10, 10, 0], [10, 0, 0], [0, 0, 0]]);
    close(num("polygon_area", json!({"points": cw})), 100.0);
    let c = run("polygon_centroid", json!({"points": cw})).unwrap();
    close(c[0].as_f64().unwrap(), 5.0);
}

#[test]
fn polygon_errors_say_what_is_wrong() {
    let two = json!([[0, 0, 0], [1, 0, 0]]);
    assert!(
        run("polygon_area", json!({"points": two}))
            .unwrap_err()
            .contains("3 or more")
    );
    let line = json!([[0, 0, 0], [1, 1, 0], [2, 2, 0]]);
    assert!(
        run("polygon_area", json!({"points": line}))
            .unwrap_err()
            .contains("no area")
    );
    assert!(
        run("polygon_centroid", json!({"points": line}))
            .unwrap_err()
            .contains("no area")
    );
}

#[test]
fn vector_angle_known_cases() {
    close(
        num("vector_angle", json!({"a": [1, 0, 0], "b": [2, 0, 0]})),
        0.0,
    );
    close(
        num("vector_angle", json!({"a": [1, 0, 0], "b": [-3, 0, 0]})),
        PI,
    );
    close(
        num("vector_angle", json!({"a": [1, 0, 0], "b": [0, 5, 0]})),
        PI / 2.0,
    );
    close(
        num("vector_angle", json!({"a": [1, 0, 0], "b": [1, 1, 0]})),
        PI / 4.0,
    );
    let e = run("vector_angle", json!({"a": [0, 0, 0], "b": [1, 0, 0]})).unwrap_err();
    assert!(e.contains("zero vector"), "{e}");
}

#[test]
fn sub_list_takes_a_run_and_refuses_one_past_the_end() {
    let v = |s: f64, c: f64| {
        run(
            "sub_list",
            json!({"values": [10, 20, 30, 40, 50], "start": s, "count": c}),
        )
    };
    assert_eq!(v(1.0, 3.0).unwrap(), json!([20.0, 30.0, 40.0]));
    assert_eq!(v(5.0, 0.0).unwrap(), json!([]));
    assert_eq!(v(0.0, 5.0).unwrap(), json!([10.0, 20.0, 30.0, 40.0, 50.0]));
    let e = v(3.0, 3.0).unwrap_err();
    assert!(e.contains("5 items") && e.contains("past the end"), "{e}");
    assert!(v(-1.0, 1.0).unwrap_err().contains("0 or more"));
}

fn run_all(component: &str, inputs: Json) -> Result<Vec<Vec<f64>>, String> {
    let g = GraphFile::from_json_str(
        &json!({"nodes": [{"id": "n","component": component,"inputs": inputs}], "wires": []})
            .to_string(),
    )
    .unwrap();
    let ev = evaluate(&g, &standard_catalog()).map_err(|e| e.to_string())?;
    Ok(ev.outputs["n"]
        .iter()
        .map(|t| {
            t.branches()
                .values()
                .flatten()
                .map(|v| v.to_json().as_f64().unwrap())
                .collect()
        })
        .collect())
}

#[test]
fn snap_rounds_to_the_nearest_multiple() {
    close(num("snap", json!({"value": 37, "step": 10})), 40.0);
    close(num("snap", json!({"value": 34.9, "step": 10})), 30.0);
    close(num("snap", json!({"value": -37, "step": 10})), -40.0);
    close(num("snap", json!({"value": 5, "step": 10})), 10.0);
    close(num("snap", json!({"value": 0.74, "step": 0.25})), 0.75);
    assert!(
        run("snap", json!({"value": 5, "step": 0}))
            .unwrap_err()
            .contains("above 0")
    );
    assert!(
        run("snap", json!({"value": 5, "step": -2}))
            .unwrap_err()
            .contains("above 0")
    );
}

#[test]
fn tally_counts_each_distinct_value() {
    let t = run_all("tally", json!({"values": [3, 1, 3, 2, 3, 1]})).unwrap();
    assert_eq!(t[0], vec![1.0, 2.0, 3.0]);
    assert_eq!(t[1], vec![2.0, 1.0, 3.0]);
    // values within the tolerance are one value
    let t = run_all("tally", json!({"values": [5.0, 5.0000004, 6]})).unwrap();
    assert_eq!(t[0].len(), 2);
    assert_eq!(t[1], vec![2.0, 1.0]);
    // an empty list gives two empty lists, not an error
    let t = run_all("tally", json!({"values": []})).unwrap();
    assert!(t[0].is_empty() && t[1].is_empty());
}
