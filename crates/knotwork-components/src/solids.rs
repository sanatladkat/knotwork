//! Solid bodies. A solid value is a recipe (basic shapes, moves and booleans); the
//! `brepkit` solid kernel builds the real body whenever a component measures it. Each
//! boolean builds its result once, so a recipe the kernel cannot do is refused where it
//! is made and the error names that component.

use crate::{add, num, spec, vector};
use brepkit_math::mat::Mat4;
use brepkit_operations::boolean::{BooleanOp, boolean};
use brepkit_operations::measure::{solid_bounding_box, solid_surface_area, solid_volume};
use brepkit_operations::primitives::{make_box, make_cylinder, make_sphere};
use brepkit_operations::tessellate::tessellate_solid;
use brepkit_operations::transform::transform_solid;
use brepkit_topology::{Topology, solid::SolidId};
use knotwork_core::{
    Catalog, ComponentError, Csg, Point3, PortSpec, Value,
    ValueType::{Number, Point, Solid, Vector},
};
use std::sync::Arc;

const DEFLECTION: f64 = 0.01;

fn err<E: std::fmt::Display>(what: &str, e: E) -> ComponentError {
    format!("{what}: {e}").into()
}

fn build(t: &mut Topology, c: &Csg) -> Result<SolidId, ComponentError> {
    match c {
        Csg::Box { x, y, z } => make_box(t, *x, *y, *z).map_err(|e| err("box", e)),
        Csg::Cylinder { radius, height } => {
            make_cylinder(t, *radius, *height).map_err(|e| err("cylinder", e))
        }
        Csg::Sphere { radius } => make_sphere(t, *radius, 32).map_err(|e| err("sphere", e)),
        Csg::Move { solid, by } => {
            let s = build(t, solid)?;
            transform_solid(t, s, &Mat4::translation(by.x, by.y, by.z))
                .map_err(|e| err("move", e))?;
            Ok(s)
        }
        Csg::Union(a, b) => combine(t, BooleanOp::Fuse, a, b, "union"),
        Csg::Difference(a, b) => combine(t, BooleanOp::Cut, a, b, "difference"),
        Csg::Intersection(a, b) => combine(t, BooleanOp::Intersect, a, b, "intersection"),
    }
}

fn combine(
    t: &mut Topology,
    op: BooleanOp,
    a: &Csg,
    b: &Csg,
    what: &str,
) -> Result<SolidId, ComponentError> {
    let (sa, sb) = (build(t, a)?, build(t, b)?);
    boolean(t, op, sa, sb).map_err(|e| {
        err(
            &format!("the solid kernel could not compute the {what}"),
            format!("{e}. Try moving the solids slightly so faces do not line up exactly"),
        )
    })
}

fn solid(v: &Value) -> Result<Arc<Csg>, ComponentError> {
    match v {
        Value::Solid(c) => Ok(c.clone()),
        other => Err(format!("expected a solid, got {}", other.ty()).into()),
    }
}

fn positive(n: f64, what: &str) -> Result<f64, ComponentError> {
    if n > 0.0 && n.is_finite() {
        Ok(n)
    } else {
        Err(format!("{what} must be greater than 0, got {n}").into())
    }
}

/// Build a recipe and check the kernel accepts it.
fn made(c: Csg) -> Result<Vec<Vec<Value>>, ComponentError> {
    build(&mut Topology::new(), &c)?;
    Ok(vec![vec![Value::Solid(Arc::new(c))]])
}

/// The display mesh of a solid: flat x,y,z positions and triangle indices.
pub fn solid_mesh(c: &Csg) -> Result<(Vec<f64>, Vec<u32>), ComponentError> {
    let mut t = Topology::new();
    let s = build(&mut t, c)?;
    let m = tessellate_solid(&t, s, DEFLECTION).map_err(|e| err("mesh", e))?;
    let pos = m
        .positions
        .iter()
        .flat_map(|p| [p.x(), p.y(), p.z()])
        .collect();
    Ok((pos, m.indices))
}

fn two(
    c: &mut Catalog,
    id: &str,
    name: &str,
    desc: &str,
    kw: &[&str],
    make: fn(Arc<Csg>, Arc<Csg>) -> Csg,
) {
    add(
        c,
        spec(
            id,
            name,
            "solids",
            desc,
            kw,
            vec![
                PortSpec::new("a", Solid, "First solid"),
                PortSpec::new("b", Solid, "Second solid"),
            ],
            vec![PortSpec::new("solid", Solid, "The resulting solid")],
        ),
        move |i| made(make(solid(&i[0])?, solid(&i[1])?)),
    );
}

pub fn register(c: &mut Catalog) {
    add(
        c,
        spec(
            "solid_box",
            "Box",
            "solids",
            "A solid rectangular block with one corner at the origin, running x, y and z in the positive directions. Use solid_move to place it.",
            &[
                "cuboid",
                "block",
                "brick",
                "cube",
                "rectangular solid",
                "slab",
                "prism",
            ],
            vec![
                PortSpec::new("x", Number, "Size along X").with_default(Value::Number(10.0)),
                PortSpec::new("y", Number, "Size along Y").with_default(Value::Number(10.0)),
                PortSpec::new("z", Number, "Size along Z").with_default(Value::Number(10.0)),
            ],
            vec![PortSpec::new("solid", Solid, "The block")],
        ),
        |i| {
            made(Csg::Box {
                x: positive(num(&i[0])?, "x")?,
                y: positive(num(&i[1])?, "y")?,
                z: positive(num(&i[2])?, "z")?,
            })
        },
    );
    add(
        c,
        spec(
            "solid_cylinder",
            "Cylinder",
            "solids",
            "A solid cylinder standing on the XY plane: its base circle is centred on the origin and it rises along Z. Use solid_move to place it.",
            &[
                "tube",
                "rod",
                "pin",
                "round bar",
                "drill",
                "hole cutter",
                "circular solid",
                "pipe",
            ],
            vec![
                PortSpec::new("radius", Number, "Radius of the circle")
                    .with_default(Value::Number(5.0)),
                PortSpec::new("height", Number, "Height along Z").with_default(Value::Number(10.0)),
            ],
            vec![PortSpec::new("solid", Solid, "The cylinder")],
        ),
        |i| {
            made(Csg::Cylinder {
                radius: positive(num(&i[0])?, "radius")?,
                height: positive(num(&i[1])?, "height")?,
            })
        },
    );
    add(
        c,
        spec(
            "solid_sphere",
            "Sphere",
            "solids",
            "A solid ball centred on the origin. Use solid_move to place it.",
            &["ball", "globe", "round solid", "orb"],
            vec![PortSpec::new("radius", Number, "Radius").with_default(Value::Number(5.0))],
            vec![PortSpec::new("solid", Solid, "The sphere")],
        ),
        |i| {
            made(Csg::Sphere {
                radius: positive(num(&i[0])?, "radius")?,
            })
        },
    );
    add(
        c,
        spec(
            "solid_move",
            "Move Solid",
            "solids",
            "Moves a solid by a vector without changing its shape.",
            &["translate", "shift", "place", "position", "offset solid"],
            vec![
                PortSpec::new("solid", Solid, "The solid to move"),
                PortSpec::new("by", Vector, "How far to move it"),
            ],
            vec![PortSpec::new("solid", Solid, "The moved solid")],
        ),
        |i| {
            made(Csg::Move {
                solid: solid(&i[0])?,
                by: vector(&i[1])?,
            })
        },
    );
    two(
        c,
        "solid_union",
        "Solid Union",
        "Joins two solids into one. Where they overlap they merge.",
        &[
            "boolean union",
            "fuse",
            "merge",
            "combine",
            "add solids",
            "join",
        ],
        Csg::Union,
    );
    two(
        c,
        "solid_difference",
        "Solid Difference",
        "Cuts the second solid out of the first. Use it for holes, pockets and slots: make the cutter as a solid, place it, and subtract it.",
        &[
            "boolean subtract",
            "cut",
            "drill",
            "hole",
            "pocket",
            "subtract solids",
            "remove material",
        ],
        Csg::Difference,
    );
    two(
        c,
        "solid_intersection",
        "Solid Intersection",
        "Keeps only the volume the two solids share.",
        &["boolean intersect", "common", "overlap", "shared volume"],
        Csg::Intersection,
    );
    add(
        c,
        spec(
            "solid_volume",
            "Solid Volume",
            "solids",
            "Measures a solid: its volume and its surface area, in the cube and square of the model's units.",
            &[
                "measure",
                "mass",
                "weight",
                "capacity",
                "area",
                "size of solid",
            ],
            vec![PortSpec::new("solid", Solid, "The solid to measure")],
            vec![
                PortSpec::new("volume", Number, "Volume"),
                PortSpec::new("area", Number, "Surface area"),
            ],
        ),
        |i| {
            let mut t = Topology::new();
            let s = build(&mut t, &*solid(&i[0])?)?;
            let v = solid_volume(&t, s, DEFLECTION).map_err(|e| err("volume", e))?;
            let a = solid_surface_area(&t, s, DEFLECTION).map_err(|e| err("area", e))?;
            Ok(vec![vec![Value::Number(v)], vec![Value::Number(a)]])
        },
    );
    add(
        c,
        spec(
            "solid_bounds",
            "Solid Bounds",
            "solids",
            "The smallest axis-aligned box around a solid, as its lowest and highest corners.",
            &["bounding box", "extents", "dimensions", "size", "envelope"],
            vec![PortSpec::new("solid", Solid, "The solid")],
            vec![
                PortSpec::new("min", Point, "Lowest corner"),
                PortSpec::new("max", Point, "Highest corner"),
            ],
        ),
        |i| {
            let mut t = Topology::new();
            let s = build(&mut t, &*solid(&i[0])?)?;
            let b = solid_bounding_box(&t, s).map_err(|e| err("bounds", e))?;
            let p = |q: brepkit_math::vec::Point3| Value::Point(Point3::new(q.x(), q.y(), q.z()));
            Ok(vec![vec![p(b.min)], vec![p(b.max)]])
        },
    );
}
