//! Circle packing: no overlaps, nothing outside the edge, plain errors, repeatable answers.

use knotwork_components::standard_catalog;
use knotwork_core::{GraphFile, evaluate};
use serde_json::{Value as Json, json};
use std::f64::consts::PI;

/// Every output port of one component, each as a flat list.
fn run_all(inputs: Json) -> Result<Vec<Vec<Json>>, String> {
    let g = GraphFile::from_json_str(
        &json!({"nodes": [{"id":"n","component":"pack_circles","inputs":inputs}], "wires": []})
            .to_string(),
    )
    .unwrap();
    let ev = evaluate(&g, &standard_catalog()).map_err(|e| e.to_string())?;
    Ok(ev.outputs["n"]
        .iter()
        .map(|port| {
            port.branches()
                .values()
                .flatten()
                .map(|v| v.to_json())
                .collect()
        })
        .collect())
}

struct Packed {
    centres: Vec<[f64; 2]>,
    radii: Vec<f64>,
    placed: usize,
    left_out: usize,
    filled: f64,
}

fn pack(radii: &[f64], boundary: &Json, gap: f64) -> Packed {
    let o = run_all(json!({"radii": radii, "boundary": boundary, "gap": gap})).unwrap();
    Packed {
        centres: o[0]
            .iter()
            .map(|p| [p[0].as_f64().unwrap(), p[1].as_f64().unwrap()])
            .collect(),
        radii: o[1].iter().map(|v| v.as_f64().unwrap()).collect(),
        placed: o[2][0].as_f64().unwrap() as usize,
        left_out: o[3][0].as_f64().unwrap() as usize,
        filled: o[4][0].as_f64().unwrap(),
    }
}

fn ring(boundary: &Json) -> Vec<[f64; 2]> {
    boundary
        .as_array()
        .unwrap()
        .iter()
        .map(|p| [p[0].as_f64().unwrap(), p[1].as_f64().unwrap()])
        .collect()
}

fn seg_dist(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dy)
}

fn inside(p: [f64; 2], r: &[[f64; 2]]) -> bool {
    let mut yes = false;
    for i in 0..r.len() {
        let (a, b) = (r[i], r[(i + 1) % r.len()]);
        if (a[1] > p[1]) != (b[1] > p[1])
            && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
        {
            yes = !yes;
        }
    }
    yes
}

/// The promise of the component: nothing overlaps and nothing crosses the edge.
fn check_valid(p: &Packed, boundary: &Json, gap: f64) {
    let r = ring(boundary);
    for (i, (c, rad)) in p.centres.iter().zip(&p.radii).enumerate() {
        assert!(inside(*c, &r), "circle {i} centre {c:?} is outside");
        for k in 0..r.len() {
            let d = seg_dist(*c, r[k], r[(k + 1) % r.len()]);
            assert!(
                d >= rad + gap - 1e-6,
                "circle {i} (r {rad}) is {d} from an edge"
            );
        }
        for j in (i + 1)..p.centres.len() {
            let d = (c[0] - p.centres[j][0]).hypot(c[1] - p.centres[j][1]);
            assert!(
                d >= rad + p.radii[j] + gap - 1e-6,
                "circles {i} and {j} overlap: {d}"
            );
        }
    }
}

#[test]
fn four_equal_circles_fill_a_square_exactly() {
    let square = json!([[0, 0, 0], [20, 0, 0], [20, 20, 0], [0, 20, 0]]);
    let p = pack(&[5.0, 5.0, 5.0, 5.0], &square, 0.0);
    assert_eq!((p.placed, p.left_out), (4, 0));
    for want in [[5.0, 5.0], [15.0, 5.0], [5.0, 15.0], [15.0, 15.0]] {
        assert!(
            p.centres
                .iter()
                .any(|c| (c[0] - want[0]).abs() < 1e-6 && (c[1] - want[1]).abs() < 1e-6),
            "no circle at {want:?}: {:?}",
            p.centres
        );
    }
    assert!((p.filled - 4.0 * PI * 25.0 / 400.0).abs() < 1e-9);
    // a fifth does not fit, and is counted, not squeezed in
    let q = pack(&[5.0; 5], &square, 0.0);
    assert_eq!((q.placed, q.left_out), (4, 1));
}

#[test]
fn a_gap_is_kept_between_circles_and_the_edge() {
    let square = json!([[0, 0, 0], [20, 0, 0], [20, 20, 0], [0, 20, 0]]);
    // with a gap of 1 the four no longer fit: each needs 5 + 1 from the edge and 5 + 5 + 1 from its neighbour
    let p = pack(&[5.0; 4], &square, 1.0);
    assert!(p.placed < 4);
    check_valid(&p, &square, 1.0);
}

#[test]
fn nothing_overlaps_or_leaves_the_shape_over_many_random_inputs() {
    let shapes = [
        json!([[0, 0, 0], [60, 0, 0], [60, 40, 0], [0, 40, 0]]),
        json!([[0, 0, 0], [50, 0, 0], [25, 43, 0]]),
        // an L, with a notch the circles must stay out of
        json!([
            [0, 0, 0],
            [40, 0, 0],
            [40, 15, 0],
            [15, 15, 0],
            [15, 40, 0],
            [0, 40, 0]
        ]),
        // clockwise, to be sure the direction does not matter
        json!([[0, 40, 0], [60, 40, 0], [60, 0, 0], [0, 0, 0]]),
    ];
    let mut seed: u64 = 12345;
    let mut next = move || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((seed >> 33) as f64) / (1u64 << 31) as f64
    };
    for case in 0..200 {
        let shape = &shapes[case % shapes.len()];
        let count = 1 + (next() * 59.0) as usize;
        let radii: Vec<f64> = (0..count).map(|_| 1.0 + next() * 5.0).collect();
        let gap = next();
        let p = pack(&radii, shape, gap);
        assert_eq!(p.placed + p.left_out, count, "case {case}");
        assert_eq!(p.centres.len(), p.placed);
        assert!(
            (0.0..=1.0).contains(&p.filled),
            "case {case} filled {}",
            p.filled
        );
        check_valid(&p, shape, gap);
        // the same input always gives the same answer
        if case % 20 == 0 {
            let again = pack(&radii, shape, gap);
            assert_eq!(p.centres, again.centres);
        }
    }
}

#[test]
fn biggest_circles_come_first() {
    let square = json!([[0, 0, 0], [60, 0, 0], [60, 60, 0], [0, 60, 0]]);
    let p = pack(&[2.0, 9.0, 4.0, 7.0], &square, 0.0);
    assert_eq!(p.radii, vec![9.0, 7.0, 4.0, 2.0]);
}

#[test]
fn errors_say_what_is_wrong() {
    let square = json!([[0, 0, 0], [20, 0, 0], [20, 20, 0], [0, 20, 0]]);
    let err = |inputs: Json| run_all(inputs).unwrap_err();
    assert!(err(json!({"radii": [3.0, 0.0], "boundary": square})).contains("item 1 is 0"));
    assert!(err(json!({"radii": [3.0, -2.0], "boundary": square})).contains("above 0"));
    assert!(err(json!({"radii": [], "boundary": square})).contains("nothing to place"));
    assert!(
        err(json!({"radii": [3.0], "boundary": square, "gap": -1.0}))
            .contains("gap must be 0 or more")
    );
    assert!(
        err(json!({"radii": [3.0], "boundary": [[0, 0, 0], [1, 0, 0]]}))
            .contains("3 or more points")
    );
    assert!(err(json!({"radii": vec![1.0; 301], "boundary": square})).contains("at most 300"));
}

#[test]
fn a_big_job_finishes() {
    // 200 circles in a 64-sided round shape: the slowest realistic case
    let corners: Vec<Json> = (0..64)
        .map(|i| {
            let a = 2.0 * PI * i as f64 / 64.0;
            json!([50.0 + 50.0 * a.cos(), 50.0 + 50.0 * a.sin(), 0])
        })
        .collect();
    let shape = Json::Array(corners);
    let radii: Vec<f64> = (0..200).map(|i| 1.5 + (i % 7) as f64 * 0.5).collect();
    let started = std::time::Instant::now();
    let p = pack(&radii, &shape, 0.2);
    check_valid(&p, &shape, 0.2);
    assert!(p.placed > 100, "only {} placed", p.placed);
    eprintln!(
        "200 circles in a 64-gon: {} placed in {:?}",
        p.placed,
        started.elapsed()
    );
}
