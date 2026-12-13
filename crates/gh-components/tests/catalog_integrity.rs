//! The catalog must never lie: every component's declared ports must match what it does.

use gh_components::standard_catalog;
use gh_core::{Access, Point3, Value, ValueType};
use std::collections::HashSet;

fn sample(ty: ValueType) -> Value {
    match ty {
        ValueType::Number => Value::Number(2.0),
        ValueType::Bool => Value::Bool(true),
        ValueType::Text => Value::Text("x".into()),
        ValueType::Point => Value::Point(Point3::new(1.0, 2.0, 3.0)),
        ValueType::Line => Value::Line {
            start: Point3::new(0.0, 0.0, 0.0),
            end: Point3::new(1.0, 1.0, 1.0),
        },
    }
}

#[test]
fn every_component_is_documented() {
    let cat = standard_catalog();
    // 10 from stage 1, plus 6 math, 7 list and 6 geometry components from stage 2.
    assert_eq!(
        cat.len(),
        29,
        "the catalog changed size; update this on purpose"
    );
    for s in cat.specs() {
        assert!(
            !s.description.trim().is_empty(),
            "{}: empty description",
            s.id
        );
        assert!(!s.keywords.is_empty(), "{}: no keywords", s.id);
        assert!(!s.outputs.is_empty(), "{}: no outputs", s.id);
        assert!(!s.tree_behavior().is_empty());
        let mut seen = HashSet::new();
        for p in s.inputs.iter().chain(&s.outputs) {
            assert!(
                !p.description.trim().is_empty(),
                "{}.{}: empty description",
                s.id,
                p.name
            );
        }
        for p in &s.inputs {
            assert!(
                seen.insert(("in", p.name.clone())),
                "{}: duplicate input {}",
                s.id,
                p.name
            );
        }
        for p in &s.outputs {
            assert!(
                seen.insert(("out", p.name.clone())),
                "{}: duplicate output {}",
                s.id,
                p.name
            );
        }
    }
}

#[test]
fn declared_outputs_match_what_components_produce() {
    let cat = standard_catalog();
    for s in cat.specs() {
        // One sample (or default) per input. List inputs get a list of three.
        let singles: Vec<Value> = s
            .inputs
            .iter()
            .map(|p| p.default.clone().unwrap_or_else(|| sample(p.ty)))
            .collect();
        for (a, p) in singles.iter().zip(&s.inputs) {
            assert_eq!(
                a.ty(),
                p.ty,
                "{}.{}: default has the wrong type",
                s.id,
                p.name
            );
        }
        let comp = cat.get(&s.id).unwrap();
        let out = if s.is_branch() {
            let lists: Vec<Vec<Value>> = s
                .inputs
                .iter()
                .zip(&singles)
                .map(|(p, v)| match p.access {
                    Access::List => vec![v.clone(); 3],
                    Access::Item => vec![v.clone()],
                })
                .collect();
            let refs: Vec<&[Value]> = lists.iter().map(Vec::as_slice).collect();
            comp.compute_branch(&refs)
        } else {
            comp.compute(&singles)
        }
        .unwrap_or_else(|e| panic!("{}: failed on sample input: {e}", s.id));
        assert_eq!(
            out.len(),
            s.outputs.len(),
            "{}: wrong number of outputs",
            s.id
        );
        for (vals, port) in out.iter().zip(&s.outputs) {
            assert!(!vals.is_empty(), "{}.{}: produced nothing", s.id, port.name);
            for v in vals {
                assert_eq!(v.ty(), port.ty, "{}.{}: wrong output type", s.id, port.name);
            }
        }
    }
}

#[test]
fn item_components_refuse_branch_calls_and_the_reverse() {
    let cat = standard_catalog();
    for s in cat.specs() {
        let comp = cat.get(&s.id).unwrap();
        if s.is_branch() {
            assert!(comp.compute(&[]).is_err(), "{} accepted an item call", s.id);
        } else {
            assert!(
                comp.compute_branch(&[]).is_err(),
                "{} accepted a branch call",
                s.id
            );
        }
    }
}

#[test]
fn search_finds_components_by_task_words() {
    let cat = standard_catalog();
    let top = |q: &str| cat.search(q).first().map(|h| h.id.clone());
    assert_eq!(top("divide evenly").as_deref(), Some("range"));
    assert_eq!(
        top("how far apart are two points").as_deref(),
        Some("distance")
    );
    assert_eq!(top("connect two points").as_deref(), Some("line"));
    assert_eq!(
        top("list of numbers with a step").as_deref(),
        Some("series")
    );
    assert_eq!(top("xyz coordinates").as_deref(), Some("construct_point"));
    assert_eq!(top("add up a list").as_deref(), Some("sum"));
    assert_eq!(top("how many items").as_deref(), Some("length"));
    assert_eq!(top("rotate a list").as_deref(), Some("shift"));
    assert_eq!(top("points along a line").as_deref(), Some("divide_line"));
    assert_eq!(top("distances").as_deref(), Some("distance"));
    assert!(cat.search("zzzz nothing matches").is_empty());
    assert!(cat.search("   ").is_empty());
}

#[test]
fn suggestions_catch_typos_and_half_remembered_names() {
    let cat = standard_catalog();
    assert_eq!(
        cat.suggest("rangee").first().map(String::as_str),
        Some("range")
    );
    assert!(cat.suggest("divid").contains(&"divide".to_string()));
    assert!(
        cat.suggest("construct_pt")
            .contains(&"construct_point".to_string())
    );
    assert!(cat.suggest("zzzzzzzzzz").is_empty());
}
