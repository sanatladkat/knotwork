//! The catalog: the only components that exist, and a way to find them by task.

use crate::component::{Component, ComponentSpec};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Catalog {
    components: BTreeMap<String, Box<dyn Component>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SearchHit {
    pub id: String,
    pub score: u32,
}

impl Catalog {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a component. Fails if the id is already taken.
    pub fn register(&mut self, c: impl Component + 'static) -> Result<(), String> {
        let id = c.spec().id.clone();
        if self.components.contains_key(&id) {
            return Err(format!("component '{id}' is already registered"));
        }
        self.components.insert(id, Box::new(c));
        Ok(())
    }

    pub fn get(&self, id: &str) -> Option<&dyn Component> {
        self.components.get(id).map(|b| b.as_ref())
    }

    pub fn specs(&self) -> impl Iterator<Item = &ComponentSpec> {
        self.components.values().map(|c| c.spec())
    }

    pub fn len(&self) -> usize {
        self.components.len()
    }

    pub fn is_empty(&self) -> bool {
        self.components.is_empty()
    }

    /// Find components for a task described in plain words, best match first.
    ///
    /// Scores each query word against the id and name (5), keywords (3),
    /// category (2), description and port names (1). Components that match
    /// no word are left out. Ties are broken by id so results are stable.
    pub fn search(&self, query: &str) -> Vec<SearchHit> {
        let words: Vec<String> = query
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_lowercase)
            .collect();
        if words.is_empty() {
            return Vec::new();
        }
        let mut hits: Vec<SearchHit> = self
            .specs()
            .filter_map(|s| {
                let score = score_spec(s, &words);
                (score > 0).then(|| SearchHit {
                    id: s.id.clone(),
                    score,
                })
            })
            .collect();
        hits.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.id.cmp(&b.id)));
        hits
    }
}

fn contains_word(haystack: &str, word: &str) -> bool {
    haystack.to_lowercase().contains(word)
}

fn score_spec(s: &ComponentSpec, words: &[String]) -> u32 {
    let mut total = 0;
    for w in words {
        let mut best = 0;
        if contains_word(&s.id, w) || contains_word(&s.name, w) {
            best = best.max(5);
        }
        if s.keywords.iter().any(|k| contains_word(k, w)) {
            best = best.max(3);
        }
        if contains_word(&s.category, w) {
            best = best.max(2);
        }
        if contains_word(&s.description, w)
            || s.inputs
                .iter()
                .chain(&s.outputs)
                .any(|p| contains_word(&p.name, w))
        {
            best = best.max(1);
        }
        total += best;
    }
    total
}
