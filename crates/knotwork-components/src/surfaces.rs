//! Surfaces. A surface value holds a NURBS surface; the maths comes from `brepkit-math`.
//! `u` and `v` on these components run from 0 to 1 across the surface whatever its own
//! parameter range is. For a loft, `u` runs from the first curve to the last and `v` runs
//! along the curves.

use crate::curves::to_nurbs;
use crate::{add, add_branch, num, spec, whole};
use brepkit_math::nurbs::NurbsSurface;
use brepkit_math::nurbs::surface_fitting::interpolate_surface;
use brepkit_math::vec::Point3 as KPoint;
use knotwork_core::{
    Catalog, ComponentError, Point3, PortSpec, SurfaceData, Value,
    ValueType::{Curve, Number, Point, Surface},
};
use std::sync::Arc;

const ALONG: usize = 40;
const PREVIEW: usize = 40;

fn err<E: std::fmt::Display>(what: &str, e: E) -> ComponentError {
    format!("{what}: {e}").into()
}
fn fp(p: KPoint) -> Point3 {
    Point3::new(p.x(), p.y(), p.z())
}

fn to_surface(d: &SurfaceData) -> Result<NurbsSurface, ComponentError> {
    NurbsSurface::new(
        d.degree_u,
        d.degree_v,
        d.knots_u.clone(),
        d.knots_v.clone(),
        d.points
            .iter()
            .map(|r| r.iter().map(|p| KPoint::new(p.x, p.y, p.z)).collect())
            .collect(),
        d.weights.clone(),
    )
    .map_err(|e| err("surface", e))
}

fn surface(v: &Value) -> Result<NurbsSurface, ComponentError> {
    match v {
        Value::Surface(s) => to_surface(s),
        other => Err(format!("expected a surface, got {}", other.ty()).into()),
    }
}

fn at(s: &NurbsSurface, u: f64, v: f64) -> Result<KPoint, ComponentError> {
    if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) {
        return Err(format!("u and v must be between 0 and 1, got u={u}, v={v}").into());
    }
    let ((u0, u1), (v0, v1)) = (s.domain_u(), s.domain_v());
    Ok(s.evaluate(u0 + (u1 - u0) * u, v0 + (v1 - v0) * v))
}

/// A grid of `n` x `n` cells over the surface as positions and triangle indices.
fn grid(s: &NurbsSurface, n: usize) -> (Vec<f64>, Vec<u32>) {
    let mut pos = Vec::with_capacity((n + 1) * (n + 1) * 3);
    for i in 0..=n {
        for j in 0..=n {
            let p = at(s, i as f64 / n as f64, j as f64 / n as f64).expect("in range");
            pos.extend([p.x(), p.y(), p.z()]);
        }
    }
    let mut idx = Vec::with_capacity(n * n * 6);
    let w = (n + 1) as u32;
    for i in 0..n as u32 {
        for j in 0..n as u32 {
            let a = i * w + j;
            idx.extend([a, a + 1, a + w, a + 1, a + w + 1, a + w]);
        }
    }
    (pos, idx)
}

/// The display mesh of a surface: flat x,y,z positions and triangle indices.
pub fn surface_mesh(d: &SurfaceData) -> Result<(Vec<f64>, Vec<u32>), ComponentError> {
    Ok(grid(&to_surface(d)?, PREVIEW))
}

fn make(s: &NurbsSurface) -> Value {
    Value::Surface(Arc::new(SurfaceData {
        degree_u: s.degree_u(),
        degree_v: s.degree_v(),
        knots_u: s.knots_u().to_vec(),
        knots_v: s.knots_v().to_vec(),
        points: s
            .control_points()
            .iter()
            .map(|r| r.iter().map(|p| fp(*p)).collect())
            .collect(),
        weights: s.weights().to_vec(),
    }))
}

pub fn register(c: &mut Catalog) {
    add_branch(
        c,
        spec(
            "loft_curves",
            "Loft Curves",
            "surfaces",
            "Stretches a smooth surface through a list of curves, in order, like a skin over ribs. Two curves give a ruled strip; three or more give a smooth surface that passes through every curve. Points on neighbouring curves are paired up by position along each curve, so curves running the same way work best.",
            &["loft", "skin", "surface through curves", "lofted surface", "blend curves", "ruled surface", "canopy", "roof surface", "freeform surface"],
            vec![
                PortSpec::new("curves", Curve, "The curves to pass through, in order (2 or more)").as_list(),
                PortSpec::new("degree", Number, "Smoothness across the curves: 1 to 3, usually 3 (lowered if there are few curves)")
                    .with_default(Value::Number(3.0)),
            ],
            vec![PortSpec::new("surface", Surface, "The lofted surface")],
        ),
        |args| {
            if args[0].len() < 2 {
                return Err(format!("a loft needs 2 or more curves, got {}", args[0].len()).into());
            }
            let d = whole(num(&args[1][0])?, "degree")?;
            if !(1..=3).contains(&d) {
                return Err(format!("degree must be from 1 to 3, got {d}").into());
            }
            let mut rows = Vec::new();
            for v in args[0] {
                let Value::Curve(cd) = v else {
                    return Err(format!("expected a curve, got {}", v.ty()).into());
                };
                let c = to_nurbs(cd)?;
                let (a, b) = c.domain();
                rows.push((0..=ALONG).map(|i| c.evaluate(a + (b - a) * i as f64 / ALONG as f64)).collect::<Vec<_>>());
            }
            let du = (d as usize).min(rows.len() - 1);
            let s = interpolate_surface(&rows, du, 3).map_err(|e| err("loft", e))?;
            Ok(vec![vec![make(&s)]])
        },
    );
    add(
        c,
        spec(
            "surface_point",
            "Point On Surface",
            "surfaces",
            "The point at position (u, v) on a surface, each from 0 to 1. For a loft, u runs from the first curve to the last and v runs along the curves.",
            &["evaluate surface", "point at uv", "sample surface"],
            vec![
                PortSpec::new("surface", Surface, "The surface"),
                PortSpec::new("u", Number, "0 to 1").with_default(Value::Number(0.5)),
                PortSpec::new("v", Number, "0 to 1").with_default(Value::Number(0.5)),
            ],
            vec![PortSpec::new("point", Point, "The point")],
        ),
        |args| {
            let s = surface(&args[0])?;
            Ok(vec![vec![Value::Point(fp(at(
                &s,
                num(&args[1])?,
                num(&args[2])?,
            )?))]])
        },
    );
    add(
        c,
        spec(
            "divide_surface",
            "Divide Surface",
            "surfaces",
            "A grid of points over a surface: (u_count + 1) x (v_count + 1) points, equally spaced in u and v (not necessarily equal distances), listed row by row.",
            &[
                "grid on surface",
                "panelize",
                "points on surface",
                "surface grid",
                "facade panels",
                "subdivide surface",
            ],
            vec![
                PortSpec::new("surface", Surface, "The surface"),
                PortSpec::new("u_count", Number, "Divisions in u (whole, 1 or more)")
                    .with_default(Value::Number(8.0)),
                PortSpec::new("v_count", Number, "Divisions in v (whole, 1 or more)")
                    .with_default(Value::Number(8.0)),
            ],
            vec![PortSpec::new(
                "points",
                Point,
                "(u_count + 1) x (v_count + 1) points, row by row",
            )],
        ),
        |args| {
            let s = surface(&args[0])?;
            let (nu, nv) = (
                whole(num(&args[1])?, "u_count")?,
                whole(num(&args[2])?, "v_count")?,
            );
            if !(1..=1000).contains(&nu) || !(1..=1000).contains(&nv) {
                return Err(format!(
                    "u_count and v_count must be from 1 to 1000, got {nu} and {nv}"
                )
                .into());
            }
            let mut out = Vec::new();
            for i in 0..=nu {
                for j in 0..=nv {
                    out.push(Value::Point(fp(at(
                        &s,
                        i as f64 / nu as f64,
                        j as f64 / nv as f64,
                    )?)));
                }
            }
            Ok(vec![out])
        },
    );
    add(
        c,
        spec(
            "surface_area",
            "Surface Area",
            "surfaces",
            "How much area a surface covers. It is measured on a fine grid, so it is close but not exact (within about 0.1% on smooth surfaces).",
            &[
                "measure surface",
                "area of surface",
                "cladding area",
                "material area",
            ],
            vec![PortSpec::new("surface", Surface, "The surface")],
            vec![PortSpec::new("area", Number, "Area")],
        ),
        |args| {
            let s = surface(&args[0])?;
            let (pos, idx) = grid(&s, 64);
            let p = |i: u32| {
                let k = i as usize * 3;
                [pos[k], pos[k + 1], pos[k + 2]]
            };
            let mut area = 0.0;
            for t in idx.chunks(3) {
                let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
                let (u, v) = (
                    [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
                    [c[0] - a[0], c[1] - a[1], c[2] - a[2]],
                );
                let n = [
                    u[1] * v[2] - u[2] * v[1],
                    u[2] * v[0] - u[0] * v[2],
                    u[0] * v[1] - u[1] * v[0],
                ];
                area += 0.5 * (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            }
            Ok(vec![vec![Value::Number(area)]])
        },
    );
}
