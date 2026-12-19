//! Smooth curves. A curve value holds a NURBS curve (degree, knots, control points,
//! weights) plus points sampled along it so a host can draw it. The curve maths is done by
//! the `brepkit-math` crate. The parameter `t` on these components always runs from 0 at the
//! start of the curve to 1 at the end, whatever the curve's own parameter range is.

use crate::{add, add_branch, num, point, spec, whole};
use brepkit_math::nurbs::projection::project_point_to_curve;
use brepkit_math::nurbs::{NurbsCurve, fitting::interpolate, knot_ops::curve_split};
use brepkit_math::vec::Point3 as KPoint;
use knotwork_core::{
    Catalog, ComponentError, CurveData, Point3, PortSpec, Value,
    ValueType::{Curve, Number, Point},
};
use std::sync::Arc;

const SAMPLES: usize = 96;

fn kp(p: &Point3) -> KPoint {
    KPoint::new(p.x, p.y, p.z)
}
fn fp(p: KPoint) -> Point3 {
    Point3::new(p.x(), p.y(), p.z())
}
fn err<E: std::fmt::Display>(what: &str, e: E) -> ComponentError {
    format!("{what}: {e}").into()
}

pub(crate) fn to_nurbs(c: &CurveData) -> Result<NurbsCurve, ComponentError> {
    NurbsCurve::new(
        c.degree,
        c.knots.clone(),
        c.points.iter().map(kp).collect(),
        c.weights.clone(),
    )
    .map_err(|e| err("curve", e))
}

fn from_nurbs(n: &NurbsCurve) -> Value {
    let (a, b) = n.domain();
    let samples = (0..=SAMPLES)
        .map(|i| fp(n.evaluate(a + (b - a) * i as f64 / SAMPLES as f64)))
        .collect();
    Value::Curve(Arc::new(CurveData {
        degree: n.degree(),
        knots: n.knots().to_vec(),
        points: n.control_points().iter().map(|p| fp(*p)).collect(),
        weights: n.weights().to_vec(),
        samples,
    }))
}

fn curve(v: &Value) -> Result<NurbsCurve, ComponentError> {
    match v {
        Value::Curve(c) => to_nurbs(c),
        other => Err(format!("expected a curve, got {}", other.ty()).into()),
    }
}

fn param(c: &NurbsCurve, t: f64) -> Result<f64, ComponentError> {
    if !(0.0..=1.0).contains(&t) {
        return Err(format!("t must be between 0 and 1, got {t}").into());
    }
    let (a, b) = c.domain();
    Ok(a + (b - a) * t)
}

/// Parameter values and the arc length reached at each, for turning lengths into parameters.
fn length_table(c: &NurbsCurve) -> Vec<(f64, f64)> {
    let (a, b) = c.domain();
    let n = 2048;
    let speed = |u: f64| c.derivatives(u, 1)[1].length();
    let mut out = vec![(a, 0.0)];
    let mut total = 0.0;
    for i in 0..n {
        let (u0, u1) = (
            a + (b - a) * i as f64 / n as f64,
            a + (b - a) * (i + 1) as f64 / n as f64,
        );
        total += (u1 - u0) / 6.0 * (speed(u0) + 4.0 * speed((u0 + u1) / 2.0) + speed(u1));
        out.push((u1, total));
    }
    out
}

fn param_at_length(table: &[(f64, f64)], target: f64) -> f64 {
    let i = table
        .partition_point(|&(_, l)| l < target)
        .clamp(1, table.len() - 1);
    let ((u0, l0), (u1, l1)) = (table[i - 1], table[i]);
    if l1 - l0 < 1e-15 {
        u0
    } else {
        u0 + (u1 - u0) * ((target - l0) / (l1 - l0)).clamp(0.0, 1.0)
    }
}

/// An arc as an exact rational curve (NURBS Book, algorithm A7.1). `plane` 0 is XY, 1 is XZ and
/// 2 is YZ; angles run from the first axis of the plane towards the second.
fn arc(
    center: Point3,
    radius: f64,
    start: f64,
    end: f64,
    plane: i64,
) -> Result<NurbsCurve, ComponentError> {
    let theta = end - start;
    let narcs = if theta <= std::f64::consts::FRAC_PI_2 {
        1
    } else if theta <= std::f64::consts::PI {
        2
    } else if theta <= 3.0 * std::f64::consts::FRAC_PI_2 {
        3
    } else {
        4
    };
    let dtheta = theta / narcs as f64;
    let w1 = (dtheta / 2.0).cos();
    let at = |a: f64, r: f64| {
        let (u, v) = (r * a.cos(), r * a.sin());
        match plane {
            1 => KPoint::new(center.x + u, center.y, center.z + v),
            2 => KPoint::new(center.x, center.y + u, center.z + v),
            _ => KPoint::new(center.x + u, center.y + v, center.z),
        }
    };
    let mut pts = vec![at(start, radius)];
    let mut wts = vec![1.0];
    for i in 0..narcs {
        let a0 = start + dtheta * i as f64;
        pts.push(at(a0 + dtheta / 2.0, radius / w1));
        wts.push(w1);
        pts.push(at(a0 + dtheta, radius));
        wts.push(1.0);
    }
    let mut knots = vec![0.0; 3];
    for i in 1..narcs {
        let k = i as f64 / narcs as f64;
        knots.extend([k, k]);
    }
    knots.extend([1.0; 3]);
    NurbsCurve::new(2, knots, pts, wts).map_err(|e| err("arc", e))
}

pub fn register(c: &mut Catalog) {
    add_branch(
        c,
        spec(
            "interpolate_curve",
            "Curve Through Points",
            "curves",
            "Draws a smooth curve that passes exactly through every point, in order. Degree 3 is the usual smooth choice; degree 1 gives straight segments between the points.",
            &[
                "spline",
                "fit curve",
                "smooth curve",
                "nurbs curve",
                "through points",
                "interpolate",
                "freeform curve",
                "curve from points",
            ],
            vec![
                PortSpec::new(
                    "points",
                    Point,
                    "Points to pass through, in order (2 or more)",
                )
                .as_list(),
                PortSpec::new("degree", Number, "Smoothness: 1 to 5, usually 3")
                    .with_default(Value::Number(3.0)),
            ],
            vec![PortSpec::new("curve", Curve, "The curve")],
        ),
        |args| {
            let pts: Vec<KPoint> = args[0]
                .iter()
                .map(|v| point(v).map(|p| kp(&p)))
                .collect::<Result<_, _>>()?;
            if pts.len() < 2 {
                return Err(format!("a curve needs 2 or more points, got {}", pts.len()).into());
            }
            let d = whole(num(&args[1][0])?, "degree")?;
            if !(1..=5).contains(&d) {
                return Err(format!("degree must be from 1 to 5, got {d}").into());
            }
            let n = interpolate(&pts, d as usize).map_err(|e| err("curve through points", e))?;
            Ok(vec![vec![from_nurbs(&n)]])
        },
    );
    add(
        c,
        spec(
            "arc_curve",
            "Arc",
            "curves",
            "An exact circular arc, in the XY plane unless the plane input says XZ or YZ, counter-clockwise from the start angle to the end angle (degrees). A sweep of 360 makes a full circle.",
            &[
                "circle",
                "arc",
                "round curve",
                "circular arc",
                "curve arc",
                "radius curve",
                "fillet shape",
            ],
            vec![
                PortSpec::new("center", Point, "Centre of the circle")
                    .with_default(Value::Point(Point3::new(0.0, 0.0, 0.0))),
                PortSpec::new("radius", Number, "Radius").with_default(Value::Number(10.0)),
                PortSpec::new("start_angle", Number, "Start angle in degrees")
                    .with_default(Value::Number(0.0)),
                PortSpec::new(
                    "end_angle",
                    Number,
                    "End angle in degrees, more than the start",
                )
                .with_default(Value::Number(90.0)),
                PortSpec::new(
                    "plane",
                    Number,
                    "Which plane it lies in: 0 = XY (flat), 1 = XZ, 2 = YZ",
                )
                .with_default(Value::Number(0.0)),
            ],
            vec![PortSpec::new("curve", Curve, "The arc")],
        ),
        |args| {
            let center = point(&args[0])?;
            let r = num(&args[1])?;
            let (a, b) = (num(&args[2])?.to_radians(), num(&args[3])?.to_radians());
            if !(r > 0.0 && r.is_finite()) {
                return Err(format!("radius must be greater than 0, got {r}").into());
            }
            if !(b > a && b - a <= std::f64::consts::TAU + 1e-9) {
                return Err(
                    "end_angle must be more than start_angle and at most 360 degrees past it"
                        .into(),
                );
            }
            let plane = whole(num(&args[4])?, "plane")?;
            if !(0..=2).contains(&plane) {
                return Err(format!("plane must be 0 (XY), 1 (XZ) or 2 (YZ), got {plane}").into());
            }
            Ok(vec![vec![from_nurbs(&arc(center, r, a, b, plane)?)]])
        },
    );
    add(
        c,
        spec(
            "curve_point",
            "Point On Curve",
            "curves",
            "The point at position t along a curve's own parameter, where 0 is the start and 1 is the end. Equal steps in t are not always equal distances; use divide_curve for equal distances.",
            &[
                "evaluate curve",
                "point at parameter",
                "sample curve",
                "position on curve",
            ],
            vec![
                PortSpec::new("curve", Curve, "The curve"),
                PortSpec::new("t", Number, "0 to 1").with_default(Value::Number(0.5)),
            ],
            vec![PortSpec::new("point", Point, "The point")],
        ),
        |args| {
            let c = curve(&args[0])?;
            let u = param(&c, num(&args[1])?)?;
            Ok(vec![vec![Value::Point(fp(c.evaluate(u)))]])
        },
    );
    add(
        c,
        spec(
            "curve_length",
            "Curve Length",
            "curves",
            "How long a curve is, measured along it.",
            &[
                "measure curve",
                "arc length",
                "length of curve",
                "perimeter",
            ],
            vec![PortSpec::new("curve", Curve, "The curve")],
            vec![PortSpec::new("length", Number, "Length")],
        ),
        |args| {
            let t = length_table(&curve(&args[0])?);
            Ok(vec![vec![Value::Number(t[t.len() - 1].1)]])
        },
    );
    add(
        c,
        spec(
            "divide_curve",
            "Divide Curve",
            "curves",
            "Cuts a curve into pieces of equal length and returns every division point, both ends included.",
            &[
                "divide curve",
                "equal parts",
                "subdivide curve",
                "points along curve",
                "measure curve",
                "even spacing",
                "distribute along curve",
            ],
            vec![
                PortSpec::new("curve", Curve, "The curve to divide"),
                PortSpec::new("count", Number, "Number of equal pieces (whole, 1 or more)")
                    .with_default(Value::Number(10.0)),
            ],
            vec![PortSpec::new(
                "points",
                Point,
                "count + 1 points from start to end",
            )],
        ),
        |args| {
            let c = curve(&args[0])?;
            let n = whole(num(&args[1])?, "count")?;
            if !(1..=100_000).contains(&n) {
                return Err(format!("count must be from 1 to 100000, got {n}").into());
            }
            let table = length_table(&c);
            let total = table[table.len() - 1].1;
            let pts = (0..=n)
                .map(|i| {
                    let u = param_at_length(&table, total * i as f64 / n as f64);
                    Value::Point(fp(c.evaluate(u)))
                })
                .collect();
            Ok(vec![pts])
        },
    );
    add(
        c,
        spec(
            "spiral_curve",
            "Spiral",
            "curves",
            "A smooth spiral that winds out from a start radius to an end radius over a number of turns, counter-clockwise around the centre in the XY plane. Give it a height to lift it as it winds, which makes a helix or a cone-shaped coil. The spacing between turns is even.",
            &[
                "helix",
                "coil",
                "spring",
                "archimedean spiral",
                "winding curve",
                "volute",
                "screw thread",
                "spiral staircase path",
            ],
            vec![
                PortSpec::new("center", Point, "Centre of the spiral")
                    .with_default(Value::Point(Point3::new(0.0, 0.0, 0.0))),
                PortSpec::new("start_radius", Number, "Radius at the start (0 or more)")
                    .with_default(Value::Number(1.0)),
                PortSpec::new("end_radius", Number, "Radius at the end (0 or more)")
                    .with_default(Value::Number(10.0)),
                PortSpec::new("turns", Number, "How many times it goes round (0.25 to 50)")
                    .with_default(Value::Number(4.0)),
                PortSpec::new(
                    "height",
                    Number,
                    "How far it rises along Z over the whole spiral (0 for flat)",
                )
                .with_default(Value::Number(0.0)),
            ],
            vec![PortSpec::new("curve", Curve, "The spiral")],
        ),
        |args| {
            let center = point(&args[0])?;
            let (r0, r1) = (num(&args[1])?, num(&args[2])?);
            let (turns, height) = (num(&args[3])?, num(&args[4])?);
            if !(r0 >= 0.0 && r1 >= 0.0 && r0.is_finite() && r1.is_finite()) {
                return Err(format!("radii must be 0 or more, got {r0} and {r1}").into());
            }
            if r0 == 0.0 && r1 == 0.0 {
                return Err("a spiral needs a start or an end radius above 0".into());
            }
            if !(0.25..=50.0).contains(&turns) {
                return Err(format!("turns must be from 0.25 to 50, got {turns}").into());
            }
            if !height.is_finite() {
                return Err("height must be a number".into());
            }
            let n = ((turns * 24.0).ceil() as usize).max(6);
            let pts: Vec<KPoint> = (0..=n)
                .map(|i| {
                    let f = i as f64 / n as f64;
                    let a = f * turns * std::f64::consts::TAU;
                    let r = r0 + (r1 - r0) * f;
                    KPoint::new(
                        center.x + r * a.cos(),
                        center.y + r * a.sin(),
                        center.z + height * f,
                    )
                })
                .collect();
            let n = interpolate(&pts, 3).map_err(|e| err("spiral", e))?;
            Ok(vec![vec![from_nurbs(&n)]])
        },
    );
    add(
        c,
        spec(
            "curve_outline",
            "Curve To Outline",
            "curves",
            "Turns a curve into a ring of points spaced evenly along it, ready to feed extrude or revolve as their outline. A closed curve (a full circle, say) gives exactly count points. An open curve gives count + 1 points, and the outline closes with a straight edge from its end back to its start. More points follow the curve more closely: the solid has a flat facet for every point.",
            &[
                "curve to polygon",
                "round outline",
                "circle to solid",
                "profile from curve",
                "smooth outline",
                "sample curve",
                "curve to points",
                "extrude a circle",
            ],
            vec![
                PortSpec::new("curve", Curve, "The curve to turn into an outline"),
                PortSpec::new("count", Number, "Points around it (whole, 3 to 2000)")
                    .with_default(Value::Number(96.0)),
            ],
            vec![PortSpec::new(
                "outline",
                Point,
                "The points, in order along the curve",
            )],
        ),
        |args| {
            let c = curve(&args[0])?;
            let n = whole(num(&args[1])?, "count")?;
            if !(3..=2000).contains(&n) {
                return Err(format!("count must be from 3 to 2000, got {n}").into());
            }
            let table = length_table(&c);
            let total = table[table.len() - 1].1;
            let at = |i: i64| {
                let u = param_at_length(&table, total * i as f64 / n as f64);
                fp(c.evaluate(u))
            };
            let closed = at(0).distance_to(&at(n)) < 1e-9 * total.max(1.0);
            let last = if closed { n - 1 } else { n };
            Ok(vec![(0..=last).map(|i| Value::Point(at(i))).collect()])
        },
    );
    add(
        c,
        spec(
            "closest_point_on_curve",
            "Closest Point On Curve",
            "curves",
            "The point on a curve nearest to a given point, and how far away it is.",
            &[
                "project point",
                "nearest point",
                "distance to curve",
                "snap to curve",
            ],
            vec![
                PortSpec::new("curve", Curve, "The curve"),
                PortSpec::new("point", Point, "The point to measure from"),
            ],
            vec![
                PortSpec::new("point", Point, "Nearest point on the curve"),
                PortSpec::new("distance", Number, "How far it is"),
            ],
        ),
        |args| {
            let c = curve(&args[0])?;
            let r = project_point_to_curve(&c, kp(&point(&args[1])?), 1e-9)
                .map_err(|e| err("closest point", e))?;
            Ok(vec![
                vec![Value::Point(fp(r.point))],
                vec![Value::Number(r.distance)],
            ])
        },
    );
    add(
        c,
        spec(
            "split_curve",
            "Split Curve",
            "curves",
            "Cuts a curve in two at position t (0 to 1, exclusive).",
            &[
                "cut curve",
                "break curve",
                "trim curve",
                "divide curve in two",
            ],
            vec![
                PortSpec::new("curve", Curve, "The curve"),
                PortSpec::new("t", Number, "Where to cut, between 0 and 1")
                    .with_default(Value::Number(0.5)),
            ],
            vec![
                PortSpec::new("first", Curve, "The part before the cut"),
                PortSpec::new("second", Curve, "The part after the cut"),
            ],
        ),
        |args| {
            let c = curve(&args[0])?;
            let t = num(&args[1])?;
            if !(t > 0.0 && t < 1.0) {
                return Err(format!("t must be between 0 and 1 (not 0 or 1), got {t}").into());
            }
            let (a, b) = curve_split(&c, param(&c, t)?).map_err(|e| err("split", e))?;
            Ok(vec![vec![from_nurbs(&a)], vec![from_nurbs(&b)]])
        },
    );
    add(
        c,
        spec(
            "offset_curve",
            "Offset Curve",
            "curves",
            "A curve running alongside another at a fixed distance, for smooth curves lying in the XY plane. A positive distance goes to the left of the direction the curve runs. It is approximate (within about 0.001% of the distance on a smooth arc) and does not handle sharp corners or curves that loop back on themselves.",
            &[
                "parallel curve",
                "offset spline",
                "outset curve",
                "inset curve",
                "curve margin",
                "shift curve sideways",
            ],
            vec![
                PortSpec::new("curve", Curve, "The curve to offset"),
                PortSpec::new(
                    "distance",
                    Number,
                    "How far to the left; negative goes right",
                )
                .with_default(Value::Number(1.0)),
            ],
            vec![PortSpec::new("curve", Curve, "The offset curve")],
        ),
        |args| {
            let c = curve(&args[0])?;
            let d = num(&args[1])?;
            if !d.is_finite() {
                return Err("distance must be a finite number".into());
            }
            let zs = c.control_points().iter().map(|p| p.z());
            let (zlo, zhi) = zs.fold((f64::MAX, f64::MIN), |(a, b), z| (a.min(z), b.max(z)));
            if zhi - zlo > 1e-9 * (1.0 + zhi.abs().max(zlo.abs())) {
                return Err("offset_curve works only on curves lying flat in the XY plane (every point at the same Z)".into());
            }
            let n = 24 + 4 * c.control_points().len();
            let mut pts = Vec::with_capacity(n + 1);
            for i in 0..=n {
                let u = param(&c, i as f64 / n as f64)?;
                let p = c.evaluate(u);
                let t = c.tangent(u).map_err(|e| err("offset", e))?;
                let len = (t.x() * t.x() + t.y() * t.y()).sqrt();
                if len < 1e-12 {
                    return Err("offset_curve works only on curves lying in the XY plane".into());
                }
                pts.push(KPoint::new(
                    p.x() - t.y() / len * d,
                    p.y() + t.x() / len * d,
                    p.z(),
                ));
            }
            let o = interpolate(&pts, 3).map_err(|e| err("offset", e))?;
            Ok(vec![vec![from_nurbs(&o)]])
        },
    );
}
