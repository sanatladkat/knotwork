//! List and tree tools and the spiral, checked against hand-worked values.

use knotwork_components::standard_catalog;
use knotwork_core::{GraphFile, evaluate};
use serde_json::{Value as Json, json};
use std::f64::consts::PI;

fn run(nodes: Json, wires: Json) -> Result<knotwork_core::Evaluation, String> {
    let g = GraphFile::from_json_str(&json!({"nodes": nodes, "wires": wires}).to_string()).unwrap();
    evaluate(&g, &standard_catalog()).map_err(|e| e.to_string())
}

fn nums(ev: &knotwork_core::Evaluation, id: &str, port: usize) -> Vec<f64> {
    ev.outputs[id][port]
        .branches()
        .values()
        .flatten()
        .map(|v| v.to_json().as_f64().unwrap())
        .collect()
}

fn first(ev: &knotwork_core::Evaluation, id: &str, port: usize) -> f64 {
    nums(ev, id, port)[0]
}

#[test]
fn sort_by_key_orders_items_by_their_keys() {
    let ev = run(
        json!([{"id":"s","component":"sort_by_key","inputs":{"values":[10,20,30,40],"keys":[3,1,4,2]}}]),
        json!([]),
    )
    .unwrap();
    assert_eq!(nums(&ev, "s", 0), vec![20., 40., 10., 30.]);
    assert_eq!(nums(&ev, "s", 1), vec![1., 2., 3., 4.]);
}

#[test]
fn equal_keys_keep_their_original_order() {
    let ev = run(
        json!([{"id":"s","component":"sort_by_key","inputs":{"values":[1,2,3,4],"keys":[5,5,1,5]}}]),
        json!([]),
    )
    .unwrap();
    assert_eq!(nums(&ev, "s", 0), vec![3., 1., 2., 4.]);
}

#[test]
fn sort_by_key_needs_one_key_per_item() {
    let e = run(
        json!([{"id":"s","component":"sort_by_key","inputs":{"values":[1,2,3],"keys":[1,2]}}]),
        json!([]),
    )
    .unwrap_err();
    assert!(e.contains("3 items but 2 keys"), "{e}");
}

#[test]
fn dedupe_keeps_the_first_of_each_in_order() {
    let ev = run(
        json!([{"id":"d","component":"dedupe","inputs":{"values":[3,1,3,2,1,3]}}]),
        json!([]),
    )
    .unwrap();
    assert_eq!(nums(&ev, "d", 0), vec![3., 1., 2.]);
    assert_eq!(first(&ev, "d", 1), 3.0);
}

#[test]
fn dedupe_treats_close_numbers_as_the_same() {
    let ev = run(
        json!([{"id":"d","component":"dedupe","inputs":{"values":[1.0,1.0000001,2.0],"tolerance":0.001}}]),
        json!([]),
    )
    .unwrap();
    assert_eq!(nums(&ev, "d", 0), vec![1.0, 2.0]);
}

#[test]
fn dedupe_works_on_points() {
    let ev = run(
        json!([
            {"id":"a","component":"construct_point","inputs":{"x":1,"y":2,"z":3}},
            {"id":"b","component":"construct_point","inputs":{"x":1,"y":2,"z":3}},
            {"id":"c","component":"construct_point","inputs":{"x":9,"y":9,"z":9}},
            {"id":"m1","component":"merge"},
            {"id":"m2","component":"merge"},
            {"id":"d","component":"dedupe"}
        ]),
        json!([
            {"from":"a.point","to":"m1.a"},{"from":"b.point","to":"m1.b"},
            {"from":"m1.values","to":"m2.a"},{"from":"c.point","to":"m2.b"},
            {"from":"m2.values","to":"d.values"}
        ]),
    )
    .unwrap();
    assert_eq!(ev.outputs["d"][0].item_count(), 2);
    assert_eq!(first(&ev, "d", 1), 1.0);
}

fn partitioned(count: u32, size: u32) -> (Vec<Json>, Vec<Json>) {
    (
        vec![
            json!({"id":"s","component":"series","inputs":{"count":count}}),
            json!({"id":"p","component":"partition","inputs":{"size":size}}),
        ],
        vec![json!({"from":"s.series","to":"p.values"})],
    )
}

#[test]
fn tree_branch_picks_one_row() {
    let (mut nodes, mut wires) = partitioned(12, 4);
    nodes.push(json!({"id":"b","component":"tree_branch","inputs":{"index":1}}));
    wires.push(json!({"from":"p.values","to":"b.values"}));
    let ev = run(json!(nodes), json!(wires)).unwrap();
    assert_eq!(nums(&ev, "b", 0), vec![4., 5., 6., 7.]);
    assert_eq!(ev.outputs["b"][0].branch_count(), 1);
}

#[test]
fn tree_branch_names_how_many_branches_there_are() {
    let (mut nodes, mut wires) = partitioned(12, 4);
    nodes.push(json!({"id":"b","component":"tree_branch","inputs":{"index":3}}));
    wires.push(json!({"from":"p.values","to":"b.values"}));
    let e = run(json!(nodes), json!(wires)).unwrap_err();
    assert!(
        e.contains("index 3 is out of range: the tree has 3 branches"),
        "{e}"
    );
}

#[test]
fn clean_tree_drops_only_the_empty_branches() {
    // 5 items in pairs: [0 1] [2 3] [4]. Keeping only the second of each pair leaves [1] [3] [].
    let ev = run(
        json!([
            {"id":"s","component":"series","inputs":{"count":5}},
            {"id":"p","component":"partition","inputs":{"size":2}},
            {"id":"k","component":"cull_pattern","inputs":{"pattern":[false,true]}},
            {"id":"c","component":"clean_tree"}
        ]),
        json!([
            {"from":"s.series","to":"p.values"},
            {"from":"p.values","to":"k.values"},
            {"from":"k.values","to":"c.values"}
        ]),
    )
    .unwrap();
    assert_eq!(ev.outputs["k"][0].branch_count(), 3);
    assert_eq!(ev.outputs["c"][0].branch_count(), 2);
    assert_eq!(nums(&ev, "c", 0), vec![1., 3.]);
}

#[test]
fn a_flat_spiral_has_the_hand_worked_length() {
    // r = 2 + 10*(theta / 2pi*5) ... r runs 2 to 12 over 5 turns: r = r0 + a*theta, a = 10/(10 pi)
    let ev = run(
        json!([
            {"id":"c","component":"spiral_curve","inputs":{"start_radius":2,"end_radius":12,"turns":5}},
            {"id":"l","component":"curve_length"}
        ]),
        json!([{"from":"c.curve","to":"l.curve"}]),
    )
    .unwrap();
    let a = 10.0 / (10.0 * PI);
    let (p0, p1) = (2.0 / a, 12.0 / a);
    let f = |p: f64| a / 2.0 * (p * (1.0 + p * p).sqrt() + p.asinh());
    let want = f(p1) - f(p0);
    let got = first(&ev, "l", 0);
    assert!(
        (got - want).abs() / want < 0.001,
        "got {got}, expected {want}"
    );
}

#[test]
fn a_rising_spiral_ends_at_the_height() {
    let ev = run(
        json!([
            {"id":"c","component":"spiral_curve","inputs":{"start_radius":5,"end_radius":5,"turns":3,"height":9}},
            {"id":"p","component":"curve_point","inputs":{"t":1}},
            {"id":"l","component":"curve_length"}
        ]),
        json!([{"from":"c.curve","to":"p.curve"},{"from":"c.curve","to":"l.curve"}]),
    )
    .unwrap();
    let end = ev.outputs["p"][0].branches().values().next().unwrap()[0].to_json();
    assert!((end[2].as_f64().unwrap() - 9.0).abs() < 1e-9);
    // a helix of radius 5, 3 turns, rising 9: sqrt((2 pi 5 3)^2 + 9^2)
    let want = ((2.0 * PI * 5.0 * 3.0_f64).powi(2) + 81.0).sqrt();
    let got = first(&ev, "l", 0);
    assert!(
        (got - want).abs() / want < 0.001,
        "got {got}, expected {want}"
    );
}

#[test]
fn bad_spirals_are_refused() {
    for (inputs, msg) in [
        (json!({"start_radius":0,"end_radius":0}), "above 0"),
        (json!({"turns":100}), "from 0.25 to 50"),
        (json!({"start_radius":-1}), "0 or more"),
    ] {
        let e = run(
            json!([{"id":"c","component":"spiral_curve","inputs":inputs}]),
            json!([]),
        )
        .unwrap_err();
        assert!(e.contains(msg), "{e}");
    }
}
