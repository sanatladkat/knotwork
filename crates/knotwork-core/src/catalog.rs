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
    /// category (2), description and port names (1). A trailing "s" is ignored,
    /// so "distances" finds `distance`. Components that match no word are left
    /// out. Words shorter than three letters are ignored. A keyword that contains
    /// the whole query gets a large bonus. Ties are broken by id so results are stable.
    pub fn search(&self, query: &str) -> Vec<SearchHit> {
        let words: Vec<String> = query
            .split(|c: char| !c.is_alphanumeric())
            // Words of one or two letters ("a", "of", "to") would match inside almost
            // any id, so they carry no information.
            .filter(|w| w.chars().count() >= 3)
            .map(str::to_lowercase)
            .collect();
        if words.is_empty() {
            return Vec::new();
        }
        let phrase = words.join(" ");
        // The query with its short words kept, for matching multi-word keywords like "add up".
        let full = query
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_lowercase)
            .collect::<Vec<_>>()
            .join(" ");
        let mut hits: Vec<SearchHit> = self
            .specs()
            .filter_map(|s| {
                let score = score_spec(s, &words, &phrase, &full);
                (score > 0).then(|| SearchHit {
                    id: s.id.clone(),
                    score,
                })
            })
            .collect();
        hits.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.id.cmp(&b.id)));
        hits
    }

    /// Up to three existing ids that look like a mistyped or half-remembered `id`.
    pub fn suggest(&self, id: &str) -> Vec<String> {
        let q = id.to_lowercase();
        let allowed = 2usize.max(q.len() / 4);
        let mut near: Vec<(usize, String)> = self
            .components
            .keys()
            .filter_map(|k| {
                let d = edit_distance(k, &q);
                let related = q.len() >= 3 && (k.contains(q.as_str()) || q.contains(k.as_str()));
                (d <= allowed || related).then(|| (d, k.clone()))
            })
            .collect();
        near.sort();
        near.into_iter().take(3).map(|(_, k)| k).collect()
    }
}

fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut cur = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
        }
        prev = cur;
    }
    prev[b.len()]
}

fn contains_word(haystack: &str, word: &str) -> bool {
    haystack.to_lowercase().contains(word)
}

/// The word itself, plus a version without a trailing "s".
fn variants(word: &str) -> Vec<&str> {
    let mut v = vec![word];
    if word.len() > 3 && word.ends_with('s') {
        v.push(&word[..word.len() - 1]);
    }
    v
}

fn score_spec(s: &ComponentSpec, words: &[String], phrase: &str, full: &str) -> u32 {
    // A keyword that contains the whole query, or a multi-word keyword that the query
    // contains, is a much stronger signal than the same words matching separately
    // in different places.
    let phrase_hit = (words.len() > 1 && s.keywords.iter().any(|k| contains_word(k, phrase)))
        || s.keywords
            .iter()
            .any(|k| k.contains(' ') && full.contains(&k.to_lowercase()));
    let mut total = if phrase_hit { 6 } else { 0 };
    for w in words {
        let mut best = 0;
        // The word as typed scores in full; its singular form scores one point less,
        // so "points" prefers a component that says "points" over one that says "point".
        for (penalty, v) in variants(w).into_iter().enumerate() {
            let penalty = penalty as u32;
            if contains_word(&s.id, v) || contains_word(&s.name, v) {
                best = best.max(5 - penalty);
            }
            if s.keywords.iter().any(|k| contains_word(k, v)) {
                best = best.max(3 - penalty);
            }
            if contains_word(&s.category, v) {
                best = best.max(2 - penalty);
            }
            if contains_word(&s.description, v)
                || s.inputs
                    .iter()
                    .chain(&s.outputs)
                    .any(|p| contains_word(&p.name, v))
            {
                best = best.max(1);
            }
        }
        total += best;
    }
    total
}
