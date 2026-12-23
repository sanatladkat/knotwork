//! The catalog must never lie: every component's declared ports must match what it does.

use knotwork_components::standard_catalog;
use knotwork_core::{Access, Point3, Value, ValueType};
use std::collections::HashSet;

const CONCRETE: [ValueType; 6] = [
    ValueType::Number,
    ValueType::Bool,
    ValueType::Text,
    ValueType::Point,
    ValueType::Vector,
    ValueType::Line,
];

fn sample(ty: ValueType) -> Value {
    match ty {
        ValueType::Number => Value::Number(2.0),
        ValueType::Bool => Value::Bool(true),
        ValueType::Text => Value::Text("x".into()),
        ValueType::Point => Value::Point(Point3::new(1.0, 2.0, 3.0)),
        ValueType::Vector => Value::Vector(Point3::new(1.0, 2.0, 3.0)),
        ValueType::Line => Value::Line {
            start: Point3::new(0.0, 0.0, 0.0),
            end: Point3::new(1.0, 1.0, 1.0),
        },
        ValueType::Solid => Value::Solid(std::sync::Arc::new(knotwork_core::Csg::Box {
            x: 2.0,
            y: 2.0,
            z: 2.0,
        })),
        ValueType::Curve => Value::Curve(std::sync::Arc::new(knotwork_core::CurveData {
            degree: 1,
            knots: vec![0.0, 0.0, 1.0, 1.0],
            points: vec![Point3::new(0.0, 0.0, 0.0), Point3::new(4.0, 3.0, 0.0)],
            weights: vec![1.0, 1.0],
            samples: vec![Point3::new(0.0, 0.0, 0.0), Point3::new(4.0, 3.0, 0.0)],
        })),
        ValueType::Surface => Value::Surface(std::sync::Arc::new(knotwork_core::SurfaceData {
            degree_u: 1,
            degree_v: 1,
            knots_u: vec![0.0, 0.0, 1.0, 1.0],
            knots_v: vec![0.0, 0.0, 1.0, 1.0],
            points: vec![
                vec![Point3::new(0.0, 0.0, 0.0), Point3::new(0.0, 4.0, 0.0)],
                vec![Point3::new(3.0, 0.0, 0.0), Point3::new(3.0, 4.0, 1.0)],
            ],
            weights: vec![vec![1.0, 1.0], vec![1.0, 1.0]],
        })),
        ValueType::Any => panic!("sample() needs a concrete type"),
    }
}

#[test]
fn every_component_is_documented() {
    let cat = standard_catalog();
    // Raise this deliberately whenever a component is added or removed.
    assert_eq!(
        cat.len(),
        110,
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

/// Lists that must have real structure to mean anything (three equal points are not a polygon).
/// Every other list input is exercised with three copies of the sample value.
fn structured_list(id: &str, port: &str) -> Option<Vec<Value>> {
    match (id, port) {
        ("offset_polygon" | "polygon_area" | "polygon_centroid", _)
        | ("pack_circles", "boundary") => Some(
            [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]]
                .iter()
                .map(|p| Value::Point(Point3::new(p[0], p[1], 0.0)))
                .collect(),
        ),
        ("solid_extrude", _) => Some(
            [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]]
                .iter()
                .map(|p| Value::Point(Point3::new(p[0], p[1], 0.0)))
                .collect(),
        ),
        ("solid_revolve", _) => Some(
            [[1.0, 0.0], [5.0, 0.0], [5.0, 10.0], [1.0, 10.0]]
                .iter()
                .map(|p| Value::Point(Point3::new(p[0], 0.0, p[1])))
                .collect(),
        ),
        _ => None,
    }
}

/// Run one component with sample inputs, binding every generic port to `bind`.
fn run_sample(
    cat: &knotwork_core::Catalog,
    id: &str,
    bind: Option<ValueType>,
) -> (Vec<Vec<Value>>, knotwork_core::ComponentSpec) {
    let s = cat.get(id).unwrap().spec().clone();
    let concrete = |p: &knotwork_core::PortSpec| {
        if p.ty == ValueType::Any {
            bind.expect("generic component needs a type")
        } else {
            p.ty
        }
    };
    let singles: Vec<Value> = s
        .inputs
        .iter()
        .map(|p| match (&p.default, p.ty) {
            (Some(d), ty) if ty != ValueType::Any => d.clone(),
            _ => sample(concrete(p)),
        })
        .collect();
    // two identical solids make a degenerate boolean, so shift every later solid input
    let mut seen_solid = false;
    let singles: Vec<Value> = singles
        .into_iter()
        .map(|v| match v {
            Value::Solid(c) if seen_solid => {
                Value::Solid(std::sync::Arc::new(knotwork_core::Csg::Move {
                    solid: c,
                    by: Point3::new(0.5, 0.5, 0.5),
                }))
            }
            Value::Solid(c) => {
                seen_solid = true;
                Value::Solid(c)
            }
            other => other,
        })
        .collect();
    for (a, p) in singles.iter().zip(&s.inputs) {
        assert_eq!(
            a.ty(),
            concrete(p),
            "{}.{}: sample has the wrong type",
            s.id,
            p.name
        );
    }
    let comp = cat.get(id).unwrap();
    let out = if s.restructures {
        // whole-tree components: give each input one branch of three copies of the sample
        let trees: Vec<knotwork_core::Tree> = s
            .inputs
            .iter()
            .zip(&singles)
            .map(|(p, v)| {
                let n = if p.ty == ValueType::Number { 1 } else { 3 };
                knotwork_core::Tree::from_list(vec![v.clone(); n])
            })
            .collect();
        knotwork_core::apply(comp, &trees)
            .map(|outs| {
                outs.iter()
                    .map(|t| t.branches().values().flatten().cloned().collect())
                    .collect()
            })
            .map_err(knotwork_core::ComponentError::from)
    } else if s.is_branch() {
        let lists: Vec<Vec<Value>> = s
            .inputs
            .iter()
            .zip(&singles)
            .map(|(p, v)| match p.access {
                Access::List => structured_list(id, &p.name).unwrap_or_else(|| vec![v.clone(); 3]),
                Access::Item => vec![v.clone()],
            })
            .collect();
        let refs: Vec<&[Value]> = lists.iter().map(Vec::as_slice).collect();
        comp.compute_branch(&refs)
    } else {
        comp.compute(&singles)
    }
    .unwrap_or_else(|e| panic!("{id} ({bind:?}): failed on sample input: {e}"));
    (out, s)
}

#[test]
fn declared_outputs_match_what_components_produce_for_every_type() {
    let cat = standard_catalog();
    for spec in cat.specs() {
        // Generic components are checked once per concrete type.
        let binds: Vec<Option<ValueType>> = if spec.is_generic() {
            CONCRETE.iter().copied().map(Some).collect()
        } else {
            vec![None]
        };
        for bind in binds {
            let (out, s) = run_sample(&cat, &spec.id, bind);
            assert_eq!(
                out.len(),
                s.outputs.len(),
                "{}: wrong number of outputs",
                s.id
            );
            for (vals, port) in out.iter().zip(&s.outputs) {
                assert!(
                    !vals.is_empty(),
                    "{}.{} ({bind:?}): produced nothing",
                    s.id,
                    port.name
                );
                let expected = if port.ty == ValueType::Any {
                    bind.unwrap()
                } else {
                    port.ty
                };
                for v in vals {
                    assert_eq!(
                        v.ty(),
                        expected,
                        "{}.{} ({bind:?}): wrong output type",
                        s.id,
                        port.name
                    );
                }
            }
        }
    }
}

#[test]
fn some_components_really_are_generic() {
    let cat = standard_catalog();
    let generic: Vec<&str> = cat
        .specs()
        .filter(|s| s.is_generic())
        .map(|s| s.id.as_str())
        .collect();
    for id in [
        "length",
        "reverse",
        "list_item",
        "shift",
        "take",
        "merge",
        "cull_pattern",
        "repeat",
        "equals",
        "if",
    ] {
        assert!(generic.contains(&id), "{id} should be generic");
    }
    for id in ["sum", "average", "sort", "add"] {
        assert!(!generic.contains(&id), "{id} should stay number-only");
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
    assert_eq!(top("join two lists").as_deref(), Some("merge"));
    assert_eq!(
        top("keep every other item").as_deref(),
        Some("cull_pattern")
    );
    assert_eq!(top("choose between two values").as_deref(), Some("if"));
    assert_eq!(top("is greater than").as_deref(), Some("larger_than"));
    assert_eq!(top("make copies").as_deref(), Some("repeat"));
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
