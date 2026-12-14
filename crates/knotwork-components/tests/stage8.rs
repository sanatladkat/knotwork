//! Graft, flatten and partition change how items are grouped into branches.
//! Every expected shape below was worked out by hand.

use knotwork_components::standard_catalog;
use knotwork_core::{GraphFile, evaluate};
use serde_json::{Value as Json, json};
use std::collections::BTreeMap;

/// Every branch of one output port, as "{path}" -> items, for the node `id`.
fn run(nodes: Json, wires: Json, id: &str, port: usize) -> BTreeMap<String, Vec<Json>> {
    let g = GraphFile::from_json_str(&json!({"nodes": nodes, "wires": wires}).to_string()).unwrap();
    let ev = evaluate(&g, &standard_catalog()).unwrap();
    ev.outputs[id][port]
        .branches()
        .iter()
        .map(|(p, vs)| (p.to_string(), vs.iter().map(|v| v.to_json()).collect()))
        .collect()
}

fn nums(v: &[f64]) -> Vec<Json> {
    v.iter().map(|x| json!(x)).collect()
}

#[test]
fn graft_gives_every_item_its_own_branch() {
    let t = run(
        json!([{"id":"g","component":"graft","inputs":{"values":[10,20,30]}}]),
        json!([]),
        "g",
        0,
    );
    assert_eq!(t.len(), 3);
    assert_eq!(t["{0;0}"], nums(&[10.0]));
    assert_eq!(t["{0;1}"], nums(&[20.0]));
    assert_eq!(t["{0;2}"], nums(&[30.0]));
}

#[test]
fn flatten_undoes_graft_and_keeps_order() {
    let t = run(
        json!([
            {"id":"g","component":"graft","inputs":{"values":[10,20,30]}},
            {"id":"f","component":"flatten"}
        ]),
        json!([{"from":"g.values","to":"f.values"}]),
        "f",
        0,
    );
    assert_eq!(t.len(), 1);
    assert_eq!(t["{0}"], nums(&[10.0, 20.0, 30.0]));
}

#[test]
fn partition_cuts_into_pieces_and_the_last_is_shorter() {
    let t = run(
        json!([{"id":"p","component":"partition","inputs":{"values":[1,2,3,4,5],"size":2}}]),
        json!([]),
        "p",
        0,
    );
    assert_eq!(t.len(), 3);
    assert_eq!(t["{0;0}"], nums(&[1.0, 2.0]));
    assert_eq!(t["{0;1}"], nums(&[3.0, 4.0]));
    assert_eq!(t["{0;2}"], nums(&[5.0]));
}

#[test]
fn a_later_component_runs_once_per_branch() {
    // 5 items in pieces of 2, then summed per piece: 3, 7, 5 (not 15)
    let t = run(
        json!([
            {"id":"p","component":"partition","inputs":{"values":[1,2,3,4,5],"size":2}},
            {"id":"s","component":"sum"}
        ]),
        json!([{"from":"p.values","to":"s.values"}]),
        "s",
        0,
    );
    assert_eq!(t["{0;0}"], nums(&[3.0]));
    assert_eq!(t["{0;1}"], nums(&[7.0]));
    assert_eq!(t["{0;2}"], nums(&[5.0]));
}

#[test]
fn grafting_twice_nests_the_paths() {
    let t = run(
        json!([
            {"id":"p","component":"partition","inputs":{"values":[1,2,3,4],"size":2}},
            {"id":"g","component":"graft"}
        ]),
        json!([{"from":"p.values","to":"g.values"}]),
        "g",
        0,
    );
    // {0;0} held [1,2] and {0;1} held [3,4]; each item now sits alone one level deeper
    assert_eq!(t.len(), 4);
    assert_eq!(t["{0;0;0}"], nums(&[1.0]));
    assert_eq!(t["{0;0;1}"], nums(&[2.0]));
    assert_eq!(t["{0;1;0}"], nums(&[3.0]));
    assert_eq!(t["{0;1;1}"], nums(&[4.0]));
}

#[test]
fn partition_refuses_a_bad_size() {
    for size in [json!(0), json!(2.5)] {
        let g = GraphFile::from_json_str(
            &json!({"nodes":[{"id":"p","component":"partition","inputs":{"values":[1,2,3],"size":size}}]})
                .to_string(),
        )
        .unwrap();
        assert!(evaluate(&g, &standard_catalog()).is_err());
    }
}
