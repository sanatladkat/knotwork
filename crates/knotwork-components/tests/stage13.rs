//! Mismatched branch structures: the error must say what is wrong and what to do.

use knotwork_components::standard_catalog;
use knotwork_core::{GraphFile, evaluate};
use serde_json::json;

fn run(
    nodes: serde_json::Value,
    wires: serde_json::Value,
) -> Result<knotwork_core::Evaluation, String> {
    let g = GraphFile::from_json_str(&json!({"nodes": nodes, "wires": wires}).to_string()).unwrap();
    evaluate(&g, &standard_catalog()).map_err(|e| e.to_string())
}

fn two_trees(a_count: u32, b_count: u32) -> Result<knotwork_core::Evaluation, String> {
    run(
        json!([
            {"id":"as","component":"series","inputs":{"count":a_count}},
            {"id":"a","component":"partition","inputs":{"size":2}},
            {"id":"bs","component":"series","inputs":{"count":b_count}},
            {"id":"b","component":"partition","inputs":{"size":2}},
            {"id":"sum","component":"add"}
        ]),
        json!([
            {"from":"as.series","to":"a.values"},
            {"from":"bs.series","to":"b.values"},
            {"from":"a.values","to":"sum.a"},
            {"from":"b.values","to":"sum.b"}
        ]),
    )
}

#[test]
fn different_branch_counts_fail_with_a_useful_message() {
    let e = two_trees(6, 4).unwrap_err();
    assert!(e.contains("input 'b' has no branch at path"), "{e}");
    assert!(e.contains("it has 2 branches"), "{e}");
    assert!(e.contains("flatten, graft or partition"), "{e}");
}

#[test]
fn matching_structures_still_work() {
    let ev = two_trees(6, 6).unwrap();
    assert_eq!(ev.outputs["sum"][0].branch_count(), 3);
}

#[test]
fn a_single_list_is_reused_in_every_branch() {
    // documents the behaviour the browser warns about
    let ev = run(
        json!([
            {"id":"as","component":"series","inputs":{"count":6}},
            {"id":"a","component":"partition","inputs":{"size":2}},
            {"id":"l","component":"series","inputs":{"count":2,"start":100}},
            {"id":"sum","component":"add"}
        ]),
        json!([
            {"from":"as.series","to":"a.values"},
            {"from":"a.values","to":"sum.a"},
            {"from":"l.series","to":"sum.b"}
        ]),
    )
    .unwrap();
    let t = &ev.outputs["sum"][0];
    assert_eq!(t.branch_count(), 3);
    assert_eq!(t.branches().values().next().unwrap().len(), 2);
}

fn flip_of(count: u32, size: u32) -> knotwork_core::Evaluation {
    run(
        json!([
            {"id":"s","component":"series","inputs":{"count":count}},
            {"id":"p","component":"partition","inputs":{"size":size}},
            {"id":"f","component":"flip"}
        ]),
        json!([
            {"from":"s.series","to":"p.values"},
            {"from":"p.values","to":"f.values"}
        ]),
    )
    .unwrap()
}

fn lists(ev: &knotwork_core::Evaluation, id: &str) -> Vec<Vec<f64>> {
    ev.outputs[id][0]
        .branches()
        .values()
        .map(|b| b.iter().map(|v| v.to_json().as_f64().unwrap()).collect())
        .collect()
}

#[test]
fn flip_turns_rows_into_columns() {
    // 0..12 in rows of 4 is [0 1 2 3] [4 5 6 7] [8 9 10 11]; the columns are [0 4 8] [1 5 9] ...
    let ev = flip_of(12, 4);
    assert_eq!(
        lists(&ev, "f"),
        vec![
            vec![0., 4., 8.],
            vec![1., 5., 9.],
            vec![2., 6., 10.],
            vec![3., 7., 11.]
        ]
    );
}

#[test]
fn flipping_twice_gets_the_rows_back() {
    let ev = run(
        json!([
            {"id":"s","component":"series","inputs":{"count":12}},
            {"id":"p","component":"partition","inputs":{"size":4}},
            {"id":"f","component":"flip"},
            {"id":"g","component":"flip"}
        ]),
        json!([
            {"from":"s.series","to":"p.values"},
            {"from":"p.values","to":"f.values"},
            {"from":"f.values","to":"g.values"}
        ]),
    )
    .unwrap();
    assert_eq!(lists(&ev, "g"), lists(&ev, "p"));
}

#[test]
fn short_rows_just_miss_the_later_columns() {
    // 0..5 in rows of 2 is [0 1] [2 3] [4]; the columns are [0 2 4] [1 3]
    let ev = flip_of(5, 2);
    assert_eq!(lists(&ev, "f"), vec![vec![0., 2., 4.], vec![1., 3.]]);
}
