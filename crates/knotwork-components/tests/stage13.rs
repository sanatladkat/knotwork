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
