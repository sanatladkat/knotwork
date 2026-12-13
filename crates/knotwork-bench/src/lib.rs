//! Scores agent-written graphs against hand-computed answers.
//!
//! Each task has a plain-language prompt and the values a correct graph must produce
//! on a node named `result`. An answer is classified by the first thing that goes wrong:
//! missing, unreadable, uses a component that does not exist, fails to validate or run,
//! gives a wrong value, or is correct.

use knotwork_core::report::run_to_json;
use knotwork_core::{Catalog, EvalError, GraphFile, evaluate};
use serde_json::Value;
use std::path::Path;

pub struct Task {
    pub id: String,
    pub prompt: String,
    pub expected: Vec<Value>,
    pub reference: Value,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Correct,
    Wrong(String),
    /// Names a component that is not in the catalog.
    Hallucinated(String),
    /// Loads, but fails to validate or run for another reason.
    Invalid(String),
    Unreadable(String),
    Missing,
}

impl Outcome {
    pub fn label(&self) -> &'static str {
        match self {
            Outcome::Correct => "correct",
            Outcome::Wrong(_) => "wrong",
            Outcome::Hallucinated(_) => "hallucinated",
            Outcome::Invalid(_) => "invalid",
            Outcome::Unreadable(_) => "unreadable",
            Outcome::Missing => "missing",
        }
    }
    fn detail(&self) -> String {
        match self {
            Outcome::Wrong(d)
            | Outcome::Hallucinated(d)
            | Outcome::Invalid(d)
            | Outcome::Unreadable(d) => d.clone(),
            _ => String::new(),
        }
    }
}

#[derive(Default, Debug, PartialEq)]
pub struct Counts {
    pub correct: usize,
    pub wrong: usize,
    pub hallucinated: usize,
    pub invalid: usize,
    pub unreadable: usize,
    pub missing: usize,
}

pub struct Report {
    pub rows: Vec<(String, Outcome)>,
}

impl Report {
    pub fn counts(&self) -> Counts {
        let mut c = Counts::default();
        for (_, o) in &self.rows {
            match o {
                Outcome::Correct => c.correct += 1,
                Outcome::Wrong(_) => c.wrong += 1,
                Outcome::Hallucinated(_) => c.hallucinated += 1,
                Outcome::Invalid(_) => c.invalid += 1,
                Outcome::Unreadable(_) => c.unreadable += 1,
                Outcome::Missing => c.missing += 1,
            }
        }
        c
    }

    pub fn render(&self) -> String {
        let mut s = String::new();
        for (id, o) in &self.rows {
            let d = o.detail();
            if d.is_empty() {
                s += &format!("{:<24} {}\n", id, o.label());
            } else {
                s += &format!("{:<24} {}: {}\n", id, o.label(), d);
            }
        }
        let c = self.counts();
        let n = self.rows.len();
        s += &format!(
            "\n{} of {} correct ({} wrong, {} hallucinated, {} invalid, {} unreadable, {} missing)\n",
            c.correct, n, c.wrong, c.hallucinated, c.invalid, c.unreadable, c.missing
        );
        s
    }
}

pub fn load_tasks(path: &Path) -> Result<Vec<Task>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let list = v
        .get("tasks")
        .and_then(Value::as_array)
        .ok_or("tasks file needs a \"tasks\" array")?;
    list.iter()
        .map(|t| {
            let field = |k: &str| t.get(k).ok_or_else(|| format!("task is missing '{k}'"));
            Ok(Task {
                id: field("id")?.as_str().ok_or("id must be text")?.to_string(),
                prompt: field("prompt")?
                    .as_str()
                    .ok_or("prompt must be text")?
                    .to_string(),
                expected: field("expected")?
                    .as_array()
                    .ok_or("expected must be a list")?
                    .clone(),
                reference: field("reference")?.clone(),
            })
        })
        .collect()
}

/// Equal, with numbers compared to a small tolerance.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => match (x.as_f64(), y.as_f64()) {
            (Some(x), Some(y)) => (x - y).abs() <= 1e-9 * x.abs().max(y.abs()).max(1.0),
            _ => false,
        },
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q))
        }
        _ => a == b,
    }
}

/// Score one graph given as text.
pub fn score_graph(task: &Task, catalog: &Catalog, text: &str) -> Outcome {
    let graph = match GraphFile::from_json_str(text) {
        Ok(g) => g,
        Err(e) => return Outcome::Unreadable(e),
    };
    let ev = match evaluate(&graph, catalog) {
        Ok(ev) => ev,
        Err(EvalError::UnknownComponent { .. }) => {
            return Outcome::Hallucinated(
                evaluate(&graph, catalog)
                    .err()
                    .map(|e| e.to_string())
                    .unwrap_or_default(),
            );
        }
        Err(e) => return Outcome::Invalid(e.to_string()),
    };
    let report = run_to_json(&graph, catalog, &ev, true, usize::MAX);
    let Some(ports) = report.nodes.get("result").and_then(Value::as_object) else {
        return Outcome::Wrong("no node named \"result\"".into());
    };
    // The first output port of `result` is the answer; its branches are joined in order.
    let Some(first) = ports.values().next().and_then(Value::as_object) else {
        return Outcome::Wrong("node \"result\" has no outputs".into());
    };
    let got: Vec<Value> = first
        .values()
        .flat_map(|b| b.as_array().cloned().unwrap_or_default())
        .collect();
    if same(
        &Value::Array(got.clone()),
        &Value::Array(task.expected.clone()),
    ) {
        Outcome::Correct
    } else {
        Outcome::Wrong(format!(
            "expected {}, got {}",
            Value::Array(task.expected.clone()),
            Value::Array(got)
        ))
    }
}

pub fn score_all(tasks: &[Task], catalog: &Catalog, dir: &Path) -> Report {
    let rows = tasks
        .iter()
        .map(|t| {
            let path = dir.join(format!("{}.json", t.id));
            let outcome = match std::fs::read_to_string(&path) {
                Ok(text) => score_graph(t, catalog, &text),
                Err(_) => Outcome::Missing,
            };
            (t.id.clone(), outcome)
        })
        .collect();
    Report { rows }
}
