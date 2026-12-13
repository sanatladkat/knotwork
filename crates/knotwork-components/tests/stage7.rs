//! Finger-jointed panels. Every expected outline below was worked out by hand on paper.

use knotwork_components::standard_catalog;
use knotwork_core::{EvalError, GraphFile, evaluate};
use serde_json::{Value as Json, json};

fn run(inputs: Json) -> Result<Vec<[f64; 2]>, EvalError> {
    let g = GraphFile::from_json_str(
        &json!({"nodes":[{"id":"n","component":"finger_rectangle","inputs":inputs}]}).to_string(),
    )
    .unwrap();
    let ev = evaluate(&g, &standard_catalog())?;
    Ok(ev.outputs["n"][0]
        .branches()
        .values()
        .flatten()
        .map(|v| {
            let j = v.to_json();
            [j[0].as_f64().unwrap(), j[1].as_f64().unwrap()]
        })
        .collect())
}

fn area(p: &[[f64; 2]]) -> f64 {
    let n = p.len();
    ((0..n)
        .map(|i| p[i][0] * p[(i + 1) % n][1] - p[(i + 1) % n][0] * p[i][1])
        .sum::<f64>()
        / 2.0)
        .abs()
}

#[test]
fn plain_rectangle_is_four_corners() {
    let p = run(json!({"width":30,"height":20})).unwrap();
    assert_eq!(p, vec![[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [0.0, 20.0]]);
}

#[test]
fn bottom_edge_with_fingers_at_the_ends() {
    // 30 long, fingers of 10: three fingers, the outer two stick out 3 below the edge.
    let p = run(json!({"width":30,"height":20,"finger":10,"depth":3,"bottom":1})).unwrap();
    assert_eq!(
        p,
        vec![
            [0.0, -3.0],
            [10.0, -3.0],
            [10.0, 0.0],
            [20.0, 0.0],
            [20.0, -3.0],
            [30.0, -3.0],
            [30.0, 20.0],
            [0.0, 20.0],
        ]
    );
    assert!((area(&p) - 660.0).abs() < 1e-9); // 600 plus two 10 x 3 fingers
}

#[test]
fn bottom_edge_with_notches_at_the_ends() {
    // the middle finger sticks out instead: it fills the notch the other panel leaves
    let p = run(json!({"width":30,"height":20,"finger":10,"depth":3,"bottom":-1})).unwrap();
    assert_eq!(
        p,
        vec![
            [0.0, 0.0],
            [10.0, 0.0],
            [10.0, -3.0],
            [20.0, -3.0],
            [20.0, 0.0],
            [30.0, 0.0],
            [30.0, 20.0],
            [0.0, 20.0],
        ]
    );
    assert!((area(&p) - 630.0).abs() < 1e-9);
}

#[test]
fn two_mating_edges_fill_each_others_gaps() {
    // together the two panels' fingers cover the whole 30 mm joint exactly once
    let a = run(json!({"width":30,"height":20,"finger":10,"depth":3,"top":1})).unwrap();
    let b = run(json!({"width":30,"height":20,"finger":10,"depth":3,"top":-1})).unwrap();
    assert!((area(&a) - area(&b) - 30.0).abs() < 1e-9); // 3 fingers' worth: 60 vs 30 extra
}

#[test]
fn fingers_on_every_edge_meet_in_square_corners() {
    // 30 x 20, fingers wanted 10, depth 3, all four edges with fingers at the ends.
    // Bottom and top: 3 fingers of 10; left and right: 3 of 6.67. Area worked out as
    // 600 + 2 x 30 + 2 x 20 x 2 ... = 600 + 60 + 60 + 40 + 40 + four 3 x 3 corners = 836.
    let p = run(json!({"width":30,"height":20,"finger":10,"depth":3,
                       "bottom":1,"right":1,"top":1,"left":1}))
    .unwrap();
    assert!((area(&p) - 836.0).abs() < 1e-9, "{}", area(&p));
    // every edge runs along X or Y: no diagonal cut across a corner
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        assert!(
            (a[0] - b[0]).abs() < 1e-9 || (a[1] - b[1]).abs() < 1e-9,
            "{a:?} -> {b:?}"
        );
    }
}

#[test]
fn finger_count_is_odd_and_follows_the_wanted_length() {
    // 100 long, wanted 12: 8.33 fingers, nearest odd count is 9 (of 11.11 each); 5 stick out
    let p = run(json!({"width":100,"height":50,"finger":12,"depth":2,"bottom":1})).unwrap();
    let bottom: Vec<_> = p.iter().filter(|q| q[1] == -2.0).collect();
    assert_eq!(bottom.len(), 10); // five fingers sticking out, two points each
}

#[test]
fn bad_settings_are_refused_with_a_reason() {
    for (inputs, word) in [
        (json!({"width":0}), "positive"),
        (json!({"finger":0}), "finger"),
        (json!({"depth":-1}), "depth"),
        (json!({"left":2}), "1, -1 or 0"),
    ] {
        let e = run(inputs).unwrap_err().to_string();
        assert!(e.contains(word), "{e}");
    }
}
