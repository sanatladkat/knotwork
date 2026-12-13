//! Components for design work: trigonometry, remap, clamp, rotate, scale, circle, grid.
//! Expected values are worked out by hand, not read back from the code.

use knotwork_components::standard_catalog;
use knotwork_core::{EvalError, GraphFile, evaluate};
use serde_json::{Value as Json, json};

fn run(graph: Json) -> Result<knotwork_core::Evaluation, EvalError> {
    let g = GraphFile::from_json_str(&graph.to_string()).expect("test graph parses");
    evaluate(&g, &standard_catalog())
}

/// Every item of the node's first output, as JSON.
fn items(component: &str, inputs: Json) -> Vec<Json> {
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

/// Equal within a small tolerance, comparing numbers inside points too.
fn near(got: &Json, want: &Json) -> bool {
    match (got, want) {
        (Json::Number(a), Json::Number(b)) => {
            (a.as_f64().unwrap() - b.as_f64().unwrap()).abs() < 1e-9
        }
        (Json::Array(a), Json::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(x, y)| near(x, y))
        }
        _ => got == want,
    }
}

fn assert_near(got: Vec<Json>, want: Json) {
    assert!(
        near(&Json::Array(got.clone()), &want),
        "got {got:?}, want {want}"
    );
}

#[test]
fn trigonometry_and_degrees() {
    assert_near(items("sine", json!({"a": 0})), json!([0.0]));
    assert_near(
        items("sine", json!({"a": std::f64::consts::FRAC_PI_2})),
        json!([1.0]),
    );
    assert_near(items("cosine", json!({"a": 0})), json!([1.0]));
    assert_near(
        items("cosine", json!({"a": std::f64::consts::PI})),
        json!([-1.0]),
    );
    assert_near(
        items("radians", json!({"a": 180})),
        json!([std::f64::consts::PI]),
    );
    assert_near(
        items("radians", json!({"a": 90})),
        json!([std::f64::consts::FRAC_PI_2]),
    );
}

#[test]
fn remap_maps_and_extends() {
    assert_near(
        items(
            "remap",
            json!({"value":5,"from_min":0,"from_max":10,"to_min":0,"to_max":100}),
        ),
        json!([50.0]),
    );
    // a reversed target range
    assert_near(
        items(
            "remap",
            json!({"value":2,"from_min":0,"from_max":10,"to_min":1,"to_max":0}),
        ),
        json!([0.8]),
    );
    // outside the source range it keeps going
    assert_near(
        items(
            "remap",
            json!({"value":15,"from_min":0,"from_max":10,"to_min":0,"to_max":100}),
        ),
        json!([150.0]),
    );
    // negative source range
    assert_near(
        items(
            "remap",
            json!({"value":0,"from_min":-5,"from_max":5,"to_min":0,"to_max":10}),
        ),
        json!([5.0]),
    );
    assert!(fails("remap", json!({"value":1,"from_min":3,"from_max":3})).contains("different"));
}

#[test]
fn clamp_limits_and_rejects_backwards_ranges() {
    assert_near(
        items("clamp", json!({"value":15,"min":0,"max":10})),
        json!([10.0]),
    );
    assert_near(
        items("clamp", json!({"value":-3,"min":0,"max":10})),
        json!([0.0]),
    );
    assert_near(
        items("clamp", json!({"value":4,"min":0,"max":10})),
        json!([4.0]),
    );
    assert!(fails("clamp", json!({"value":1,"min":5,"max":2})).contains("larger than max"));
}

#[test]
fn rotate_point_turns_about_a_vertical_axis() {
    let quarter = std::f64::consts::FRAC_PI_2;
    assert_near(
        items("rotate_point", json!({"point":[1,0,0],"angle":quarter})),
        json!([[0.0, 1.0, 0.0]]),
    );
    // about another centre: (2,1) is one unit right of (1,1); a half turn puts it one unit left
    assert_near(
        items(
            "rotate_point",
            json!({"point":[2,1,0],"center":[1,1,0],"angle":std::f64::consts::PI}),
        ),
        json!([[0.0, 1.0, 0.0]]),
    );
    // height is untouched, and angle 0 changes nothing
    assert_near(
        items("rotate_point", json!({"point":[3,4,7],"angle":0})),
        json!([[3.0, 4.0, 7.0]]),
    );
    assert_near(
        items("rotate_point", json!({"point":[1,0,5],"angle":quarter})),
        json!([[0.0, 1.0, 5.0]]),
    );
}

#[test]
fn scale_point_about_a_centre() {
    assert_near(
        items(
            "scale_point",
            json!({"point":[2,2,2],"center":[1,1,1],"factor":2}),
        ),
        json!([[3.0, 3.0, 3.0]]),
    );
    assert_near(
        items("scale_point", json!({"point":[4,0,0],"factor":0.5})),
        json!([[2.0, 0.0, 0.0]]),
    );
    assert_near(
        items(
            "scale_point",
            json!({"point":[4,2,1],"center":[1,1,1],"factor":0}),
        ),
        json!([[1.0, 1.0, 1.0]]),
    );
    assert_near(
        items("scale_point", json!({"point":[3,0,0],"factor":-1})),
        json!([[-3.0, 0.0, 0.0]]),
    );
}

#[test]
fn circle_points_are_evenly_spaced_and_not_repeated() {
    assert_near(
        items("circle_points", json!({"radius":2,"count":4})),
        json!([
            [2.0, 0.0, 0.0],
            [0.0, 2.0, 0.0],
            [-2.0, 0.0, 0.0],
            [0.0, -2.0, 0.0]
        ]),
    );
    assert_near(
        items(
            "circle_points",
            json!({"radius":1,"count":2,"center":[5,5,1]}),
        ),
        json!([[6.0, 5.0, 1.0], [4.0, 5.0, 1.0]]),
    );
    assert_eq!(items("circle_points", json!({"count": 12})).len(), 12);
    assert!(fails("circle_points", json!({"count":0})).contains("count"));
    assert!(fails("circle_points", json!({"count":2.5})).contains("whole"));
}

#[test]
fn grid_goes_row_by_row() {
    assert_near(
        items(
            "grid",
            json!({"count_x":3,"count_y":2,"spacing_x":2,"spacing_y":1}),
        ),
        json!([
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 0.0],
            [4.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [2.0, 1.0, 0.0],
            [4.0, 1.0, 0.0]
        ]),
    );
    assert_eq!(items("grid", json!({})).len(), 25);
    assert!(fails("grid", json!({"count_x":0})).contains("1 or more"));
    assert!(fails("grid", json!({"count_x":5000,"count_y":5000})).contains("at most"));
}

/// The pieces working together: a twisting tower of square floors, checked by hand.
/// Floor i is a 4-point circle of radius 1 rotated by i * 90 degrees, so floor 1's first
/// corner is where floor 0's second corner is.
#[test]
fn twisting_floors_compose() {
    let ev = run(json!({
        "nodes": [
            {"id":"corners","component":"circle_points","inputs":{"radius":1,"count":4}},
            {"id":"turn","component":"radians","inputs":{"a":90}},
            {"id":"floor1","component":"rotate_point"}
        ],
        "wires": [
            {"from":"corners.points","to":"floor1.point"},
            {"from":"turn.result","to":"floor1.angle"}
        ]
    }))
    .unwrap();
    let got: Vec<Json> = ev.outputs["floor1"][0]
        .branches()
        .values()
        .flatten()
        .map(|v| v.to_json())
        .collect();
    assert_near(
        got,
        json!([
            [0.0, 1.0, 0.0],
            [-1.0, 0.0, 0.0],
            [0.0, -1.0, 0.0],
            [1.0, 0.0, 0.0]
        ]),
    );
}
