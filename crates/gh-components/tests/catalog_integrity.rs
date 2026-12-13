//! The catalog must never lie: every component's declared ports must match what it does.

use gh_components::standard_catalog;
use gh_core::{Point3, Value, ValueType};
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
    assert!(cat.len() >= 10, "expected the 10 starter components");
    for s in cat.specs() {
        assert!(
            !s.description.trim().is_empty(),
            "{}: empty description",
            s.id
        );
        assert!(!s.keywords.is_empty(), "{}: no keywords", s.id);
        assert!(!s.outputs.is_empty(), "{}: no outputs", s.id);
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
        let args: Vec<Value> = s
            .inputs
            .iter()
            .map(|p| p.default.clone().unwrap_or_else(|| sample(p.ty)))
            .collect();
        for (a, p) in args.iter().zip(&s.inputs) {
            assert_eq!(
                a.ty(),
                p.ty,
                "{}.{}: default has the wrong type",
                s.id,
                p.name
            );
        }
        let out = cat
            .get(&s.id)
            .unwrap()
            .compute(&args)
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
    assert!(cat.search("zzzz nothing matches").is_empty());
    assert!(cat.search("   ").is_empty());
}
