//! Flat shapes. Areas and corner positions are worked out by hand.

use knotwork_components::standard_catalog;
use knotwork_core::{EvalError, GraphFile, evaluate};
use serde_json::{Value as Json, json};

fn run(inputs: Json) -> Result<Vec<[f64; 3]>, EvalError> {
    let g = GraphFile::from_json_str(
        &json!({"nodes":[{"id":"n","component":"offset_polygon","inputs":inputs}]}).to_string(),
    )
    .unwrap();
    let ev = evaluate(&g, &standard_catalog())?;
    Ok(ev.outputs["n"][0]
        .branches()
        .values()
        .flatten()
        .map(|v| {
            let j = v.to_json();
            [
                j[0].as_f64().unwrap(),
                j[1].as_f64().unwrap(),
                j[2].as_f64().unwrap(),
            ]
        })
        .collect())
}

fn area(p: &[[f64; 3]]) -> f64 {
    let n = p.len();
    ((0..n)
        .map(|i| p[i][0] * p[(i + 1) % n][1] - p[(i + 1) % n][0] * p[i][1])
        .sum::<f64>()
        / 2.0)
        .abs()
}

fn bounds(p: &[[f64; 3]]) -> ([f64; 2], [f64; 2]) {
    let f = |k: usize, g: fn(f64, f64) -> f64, init: f64| p.iter().fold(init, |a, q| g(a, q[k]));
    (
        [f(0, f64::min, f64::MAX), f(0, f64::max, f64::MIN)],
        [f(1, f64::min, f64::MAX), f(1, f64::max, f64::MIN)],
    )
}

const SQUARE: [[i32; 3]; 4] = [[0, 0, 5], [10, 0, 5], [10, 10, 5], [0, 10, 5]];

#[test]
fn growing_a_square_by_one_adds_a_unit_all_round() {
    let out = run(json!({"points": SQUARE, "distance": 1})).unwrap();
    let (x, y) = bounds(&out);
    assert_eq!((x, y), ([-1.0, 11.0], [-1.0, 11.0]));
    assert!((area(&out) - 144.0).abs() < 1e-6, "area {}", area(&out));
    assert!(out.iter().all(|p| p[2] == 5.0), "z is carried over");
}

#[test]
fn shrinking_a_square_moves_the_edges_in() {
    let out = run(json!({"points": SQUARE, "distance": -2})).unwrap();
    let (x, y) = bounds(&out);
    assert_eq!((x, y), ([2.0, 8.0], [2.0, 8.0]));
    assert!((area(&out) - 36.0).abs() < 1e-6, "area {}", area(&out));
}

#[test]
fn round_corners_cut_the_grown_corners() {
    let sharp = area(&run(json!({"points": SQUARE, "distance": 1})).unwrap());
    let round_out = run(json!({"points": SQUARE, "distance": 1, "round_corners": true})).unwrap();
    // 100 (square) + 4 edges of 10 x 1 + 4 quarter circles of radius 1 = 140 + pi
    let expect = 140.0 + std::f64::consts::PI;
    assert!(area(&round_out) < sharp);
    assert!(
        (area(&round_out) - expect).abs() < 0.1,
        "area {}",
        area(&round_out)
    );
    assert!(round_out.len() > 8, "rounded corners need extra points");
}

#[test]
fn zero_distance_gives_back_the_same_shape() {
    let out = run(json!({"points": SQUARE, "distance": 0})).unwrap();
    assert!((area(&out) - 100.0).abs() < 1e-6);
}

#[test]
fn bad_input_is_explained() {
    let e = run(json!({"points": [[0,0,0],[1,0,0]], "distance": 1}))
        .unwrap_err()
        .to_string();
    assert!(e.contains("3 or more"), "{e}");
    let e = run(json!({"points": SQUARE, "distance": -6}))
        .unwrap_err()
        .to_string();
    assert!(e.contains("disappears"), "{e}");
}
