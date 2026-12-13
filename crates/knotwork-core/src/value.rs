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
        }
    }
}
