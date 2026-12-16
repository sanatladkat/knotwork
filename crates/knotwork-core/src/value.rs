//! The values that flow along wires.

use std::fmt;

/// A point in 3D space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Point3 {
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub fn distance_to(&self, other: &Point3) -> f64 {
        let (dx, dy, dz) = (self.x - other.x, self.y - other.y, self.z - other.z);
        (dx * dx + dy * dy + dz * dz).sqrt()
    }

    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!([self.x, self.y, self.z])
    }

    pub fn from_json(j: &serde_json::Value) -> Result<Self, String> {
        let a = j.as_array().ok_or("a point must be an array [x, y, z]")?;
        if a.len() != 3 {
            return Err(format!("a point needs 3 numbers, got {}", a.len()));
        }
        let n = |i: usize| {
            a[i].as_f64()
                .ok_or_else(|| format!("point coordinate {i} is not a number"))
        };
        Ok(Self::new(n(0)?, n(1)?, n(2)?))
    }
}

/// The type of a port. Wires may only connect ports of the same type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ValueType {
    Number,
    Bool,
    Text,
    Point,
    /// A direction and size, not a position. Written `{"vector": [x, y, z]}`.
    Vector,
    Line,
    /// A 3D solid body, kept as the recipe that builds it.
    Solid,
    /// A smooth NURBS curve (a line, arc or free-form curve).
    Curve,
    /// A smooth NURBS surface, such as a loft through curves.
    Surface,
    /// Only for ports. A generic port accepts any one concrete type. All generic ports
    /// of a component must end up with the same type in a given graph.
    Any,
}

impl ValueType {
    pub fn name(&self) -> &'static str {
        match self {
            ValueType::Number => "number",
            ValueType::Bool => "bool",
            ValueType::Text => "text",
            ValueType::Point => "point",
            ValueType::Vector => "vector",
            ValueType::Line => "line",
            ValueType::Solid => "solid",
            ValueType::Curve => "curve",
            ValueType::Surface => "surface",
            ValueType::Any => "any",
        }
    }
}

impl fmt::Display for ValueType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// A single value.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Number(f64),
    Bool(bool),
    Text(String),
    Point(Point3),
    Vector(Point3),
    Line { start: Point3, end: Point3 },
    Solid(std::sync::Arc<Csg>),
    Curve(std::sync::Arc<CurveData>),
    Surface(std::sync::Arc<SurfaceData>),
}

/// A NURBS surface: degrees, knots and a grid of weighted control points (`points[row][col]`).
#[derive(Debug, Clone, PartialEq)]
pub struct SurfaceData {
    pub degree_u: usize,
    pub degree_v: usize,
    pub knots_u: Vec<f64>,
    pub knots_v: Vec<f64>,
    pub points: Vec<Vec<Point3>>,
    pub weights: Vec<Vec<f64>>,
}

impl SurfaceData {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "degree_u": self.degree_u, "degree_v": self.degree_v,
            "knots_u": self.knots_u, "knots_v": self.knots_v,
            "points": self.points.iter().map(|r| r.iter().map(Point3::to_json).collect::<Vec<_>>()).collect::<Vec<_>>(),
            "weights": self.weights,
        })
    }

    pub fn from_json(j: &serde_json::Value) -> Result<Self, String> {
        let nums = |k: &str| -> Result<Vec<f64>, String> {
            j.get(k)
                .and_then(|v| v.as_array())
                .ok_or(format!("surface is missing '{k}'"))?
                .iter()
                .map(|v| v.as_f64().ok_or(format!("'{k}' must hold numbers")))
                .collect()
        };
        let deg = |k: &str| {
            j.get(k)
                .and_then(|v| v.as_u64())
                .map(|v| v as usize)
                .ok_or(format!("surface is missing '{k}'"))
        };
        let rows = j
            .get("points")
            .and_then(|v| v.as_array())
            .ok_or("surface is missing 'points'")?;
        let points = rows
            .iter()
            .map(|r| {
                r.as_array()
                    .ok_or("points must be rows".to_string())?
                    .iter()
                    .map(Point3::from_json)
                    .collect::<Result<Vec<_>, _>>()
            })
            .collect::<Result<Vec<_>, _>>()?;
        let weights = j
            .get("weights")
            .and_then(|v| v.as_array())
            .ok_or("surface is missing 'weights'")?
            .iter()
            .map(|r| {
                r.as_array()
                    .ok_or("weights must be rows".to_string())?
                    .iter()
                    .map(|v| v.as_f64().ok_or("weights must be numbers".to_string()))
                    .collect::<Result<Vec<_>, _>>()
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            degree_u: deg("degree_u")?,
            degree_v: deg("degree_v")?,
            knots_u: nums("knots_u")?,
            knots_v: nums("knots_v")?,
            points,
            weights,
        })
    }
}

/// A NURBS curve: its degree, knots, control points and weights, plus points sampled
/// along it for drawing. The curve kernel works on the first four; hosts draw the last.
#[derive(Debug, Clone, PartialEq)]
pub struct CurveData {
    pub degree: usize,
    pub knots: Vec<f64>,
    pub points: Vec<Point3>,
    pub weights: Vec<f64>,
    pub samples: Vec<Point3>,
}

/// How a solid is built: a basic shape, a move, or a boolean of two solids. The solid
/// kernel turns a recipe into a real body when something needs to measure or show it.
#[derive(Debug, Clone, PartialEq)]
pub enum Csg {
    Box {
        x: f64,
        y: f64,
        z: f64,
    },
    Cylinder {
        radius: f64,
        height: f64,
    },
    Sphere {
        radius: f64,
    },
    Move {
        solid: std::sync::Arc<Csg>,
        by: Point3,
    },
    Union(std::sync::Arc<Csg>, std::sync::Arc<Csg>),
    Difference(std::sync::Arc<Csg>, std::sync::Arc<Csg>),
    Intersection(std::sync::Arc<Csg>, std::sync::Arc<Csg>),
    /// A flat outline (x and y of each point) pushed up along Z.
    Extrude {
        profile: Vec<Point3>,
        height: f64,
    },
    /// A flat outline (x = distance from the Z axis, z = height) spun around the Z axis.
    Revolve {
        profile: Vec<Point3>,
        degrees: f64,
    },
}

impl Csg {
    /// The recipe as a JSON tree, so a host can rebuild and draw the solid.
    pub fn to_json(&self) -> serde_json::Value {
        use serde_json::json;
        match self {
            Csg::Box { x, y, z } => json!({"op": "box", "x": x, "y": y, "z": z}),
            Csg::Cylinder { radius, height } => {
                json!({"op": "cylinder", "radius": radius, "height": height})
            }
            Csg::Sphere { radius } => json!({"op": "sphere", "radius": radius}),
            Csg::Move { solid, by } => {
                json!({"op": "move", "solid": solid.to_json(), "by": by.to_json()})
            }
            Csg::Union(a, b) => json!({"op": "union", "a": a.to_json(), "b": b.to_json()}),
            Csg::Difference(a, b) => {
                json!({"op": "difference", "a": a.to_json(), "b": b.to_json()})
            }
            Csg::Intersection(a, b) => {
                json!({"op": "intersection", "a": a.to_json(), "b": b.to_json()})
            }
            Csg::Extrude { profile, height } => {
                let pts: Vec<_> = profile.iter().map(|p| p.to_json()).collect();
                json!({"op": "extrude", "profile": pts, "height": height})
            }
            Csg::Revolve { profile, degrees } => {
                let pts: Vec<_> = profile.iter().map(|p| p.to_json()).collect();
                json!({"op": "revolve", "profile": pts, "degrees": degrees})
            }
        }
    }

    pub fn from_json(j: &serde_json::Value) -> Result<Csg, String> {
        use std::sync::Arc;
        let num = |k: &str| {
            j.get(k)
                .and_then(|v| v.as_f64())
                .ok_or_else(|| format!("solid recipe is missing number '{k}'"))
        };
        let sub = |k: &str| {
            j.get(k)
                .ok_or_else(|| format!("solid recipe is missing '{k}'"))
                .and_then(Csg::from_json)
                .map(Arc::new)
        };
        match j.get("op").and_then(|v| v.as_str()) {
            Some("box") => Ok(Csg::Box {
                x: num("x")?,
                y: num("y")?,
                z: num("z")?,
            }),
            Some("cylinder") => Ok(Csg::Cylinder {
                radius: num("radius")?,
                height: num("height")?,
            }),
            Some("sphere") => Ok(Csg::Sphere {
                radius: num("radius")?,
            }),
            Some("move") => Ok(Csg::Move {
                solid: sub("solid")?,
                by: Point3::from_json(j.get("by").ok_or("solid recipe is missing 'by'")?)?,
            }),
            Some("union") => Ok(Csg::Union(sub("a")?, sub("b")?)),
            Some("difference") => Ok(Csg::Difference(sub("a")?, sub("b")?)),
            Some("intersection") => Ok(Csg::Intersection(sub("a")?, sub("b")?)),
            Some(kind @ ("extrude" | "revolve")) => {
                let profile = j
                    .get("profile")
                    .and_then(|v| v.as_array())
                    .ok_or("solid recipe is missing 'profile'")?
                    .iter()
                    .map(Point3::from_json)
                    .collect::<Result<Vec<_>, _>>()?;
                if kind == "extrude" {
                    Ok(Csg::Extrude {
                        profile,
                        height: num("height")?,
                    })
                } else {
                    Ok(Csg::Revolve {
                        profile,
                        degrees: num("degrees")?,
                    })
                }
            }
            other => Err(format!("unknown solid recipe step {other:?}")),
        }
    }
}

impl fmt::Display for Csg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let n = fmt_number;
        match self {
            Csg::Box { x, y, z } => write!(f, "box({}, {}, {})", n(*x), n(*y), n(*z)),
            Csg::Cylinder { radius, height } => {
                write!(f, "cylinder({}, {})", n(*radius), n(*height))
            }
            Csg::Sphere { radius } => write!(f, "sphere({})", n(*radius)),
            Csg::Move { solid, by } => write!(f, "move({solid}, {by})"),
            Csg::Union(a, b) => write!(f, "union({a}, {b})"),
            Csg::Difference(a, b) => write!(f, "difference({a}, {b})"),
            Csg::Intersection(a, b) => write!(f, "intersection({a}, {b})"),
            Csg::Extrude { profile, height } => {
                write!(f, "extrude({} points, {})", profile.len(), n(*height))
            }
            Csg::Revolve { profile, degrees } => {
                write!(
                    f,
                    "revolve({} points, {} degrees)",
                    profile.len(),
                    n(*degrees)
                )
            }
        }
    }
}

impl Value {
    pub fn ty(&self) -> ValueType {
        match self {
            Value::Number(_) => ValueType::Number,
            Value::Bool(_) => ValueType::Bool,
            Value::Text(_) => ValueType::Text,
            Value::Point(_) => ValueType::Point,
            Value::Vector(_) => ValueType::Vector,
            Value::Line { .. } => ValueType::Line,
            Value::Solid(_) => ValueType::Solid,
            Value::Curve(_) => ValueType::Curve,
            Value::Surface(_) => ValueType::Surface,
        }
    }

    pub fn to_json(&self) -> serde_json::Value {
        match self {
            Value::Number(n) => serde_json::json!(n),
            Value::Bool(b) => serde_json::json!(b),
            Value::Text(s) => serde_json::json!(s),
            Value::Point(p) => p.to_json(),
            Value::Vector(v) => serde_json::json!({ "vector": v.to_json() }),
            Value::Line { start, end } => {
                serde_json::json!({ "start": start.to_json(), "end": end.to_json() })
            }
            Value::Solid(c) => serde_json::json!({ "solid": c.to_string(), "recipe": c.to_json() }),
            Value::Surface(sf) => serde_json::json!({
                "surface": format!("{}x{} control point surface", sf.points.len(), sf.points.first().map_or(0, Vec::len)),
                "data": sf.to_json(),
            }),
            Value::Curve(c) => serde_json::json!({
                "curve": format!("degree {} curve through {} control points", c.degree, c.points.len()),
                "samples": c.samples.iter().map(Point3::to_json).collect::<Vec<_>>(),
            }),
        }
    }

    /// Work out the type of one JSON item: a number, true/false, a string, a line
    /// object with "start" and "end", or an array of exactly three numbers (a point).
    pub fn infer_item_type(j: &serde_json::Value) -> Result<ValueType, String> {
        use serde_json::Value as J;
        match j {
            J::Number(_) => Ok(ValueType::Number),
            J::Bool(_) => Ok(ValueType::Bool),
            J::String(_) => Ok(ValueType::Text),
            J::Object(o) if o.contains_key("start") && o.contains_key("end") => Ok(ValueType::Line),
            J::Object(o) if o.contains_key("vector") => Ok(ValueType::Vector),
            J::Array(items) if items.len() == 3 && items.iter().all(J::is_number) => {
                Ok(ValueType::Point)
            }
            other => Err(format!("cannot tell what type {other} is")),
        }
    }

    /// Work out the type of a literal given to a generic port. On a generic port a JSON
    /// array is always a list and takes the type of its first item, so three numbers
    /// `[1, 2, 3]` are a list of numbers and a single point is written `[[1, 2, 3]]`.
    pub fn infer_type(j: &serde_json::Value) -> Result<ValueType, String> {
        match j {
            serde_json::Value::Array(items) => match items.first() {
                Some(first) => Self::infer_item_type(first),
                None => Err("cannot tell the type of an empty list".to_string()),
            },
            single => Self::infer_item_type(single),
        }
    }

    /// Parse a JSON literal as a single value of the expected type.
    pub fn from_json(j: &serde_json::Value, ty: ValueType) -> Result<Value, String> {
        match ty {
            ValueType::Any => Self::from_json(j, Self::infer_item_type(j)?),
            ValueType::Number => j
                .as_f64()
                .map(Value::Number)
                .ok_or_else(|| format!("expected a number, got {j}")),
            ValueType::Bool => j
                .as_bool()
                .map(Value::Bool)
                .ok_or_else(|| format!("expected true or false, got {j}")),
            ValueType::Text => j
                .as_str()
                .map(|s| Value::Text(s.to_string()))
                .ok_or_else(|| format!("expected a string, got {j}")),
            ValueType::Point => Point3::from_json(j).map(Value::Point),
            ValueType::Vector => {
                // `{"vector": [x, y, z]}`, or just `[x, y, z]` where a vector is expected
                let inner = j.get("vector").unwrap_or(j);
                Point3::from_json(inner)
                    .map(Value::Vector)
                    .map_err(|e| e.replace("point", "vector"))
            }
            ValueType::Surface => Err(
                "a surface cannot be written as a literal; build it with loft_curves".to_string(),
            ),
            ValueType::Curve => Err(
                "a curve cannot be written as a literal; build it with interpolate_curve or arc_curve"
                    .to_string(),
            ),
            ValueType::Solid => Err(
                "a solid cannot be written as a literal; build it with box, cylinder or sphere"
                    .to_string(),
            ),
            ValueType::Line => {
                let start = j.get("start").ok_or("a line needs a 'start' point")?;
                let end = j.get("end").ok_or("a line needs an 'end' point")?;
                Ok(Value::Line {
                    start: Point3::from_json(start)?,
                    end: Point3::from_json(end)?,
                })
            }
        }
    }
}

fn fmt_number(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 1e15 {
        return format!("{n:.0}");
    }
    let s = format!("{n:.6}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

impl fmt::Display for Point3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "({}, {}, {})",
            fmt_number(self.x),
            fmt_number(self.y),
            fmt_number(self.z)
        )
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Number(n) => f.write_str(&fmt_number(*n)),
            Value::Bool(b) => write!(f, "{b}"),
            Value::Text(s) => write!(f, "{s:?}"),
            Value::Point(p) => write!(f, "{p}"),
            Value::Vector(v) => write!(
                f,
                "<{}, {}, {}>",
                fmt_number(v.x),
                fmt_number(v.y),
                fmt_number(v.z)
            ),
            Value::Line { start, end } => write!(f, "{start} -> {end}"),
            Value::Solid(c) => write!(f, "solid {c}"),
            Value::Surface(sf) => write!(
                f,
                "surface ({}x{} control points)",
                sf.points.len(),
                sf.points.first().map_or(0, Vec::len)
            ),
            Value::Curve(c) => write!(
                f,
                "curve (degree {}, {} control points)",
                c.degree,
                c.points.len()
            ),
        }
    }
}
