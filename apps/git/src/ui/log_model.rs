use std::collections::HashMap;
use std::ops::Range;
use std::time::Instant;

use ui_kit_gpui::commit_graph::CommitGraph;

use super::scroll_keep::ScrollKeep;
use crate::git::record::Commit;

const LANE_CAP: usize = 10;

pub struct LogModel {
    pub commits: Vec<Commit>,
    ids: HashMap<String, u32>,
    pub graph: CommitGraph<u32>,
    head_hash: Option<String>,
    pub head_index: Option<usize>,
    query: String,
    shown: Option<Vec<usize>>,
    pub loading: bool,
    pub error: Option<String>,
    pub selected: Option<usize>,
    pub pending: Option<String>,
    pub switched: Instant,
    pub keep: Option<ScrollKeep<String>>,
}

impl LogModel {
    pub fn new(head_hash: Option<String>, query: &str) -> Self {
        let mut model = LogModel {
            commits: Vec::new(),
            ids: HashMap::new(),
            graph: CommitGraph::with_lane_cap(LANE_CAP),
            head_hash,
            head_index: None,
            query: String::new(),
            shown: None,
            loading: false,
            error: None,
            selected: None,
            pending: None,
            switched: Instant::now(),
            keep: None,
        };
        model.set_query(query);
        model
    }

    fn id(&mut self, hash: &str) -> u32 {
        if let Some(&id) = self.ids.get(hash) {
            return id;
        }
        let id = self.ids.len() as u32;
        self.ids.insert(hash.to_string(), id);
        id
    }

    pub fn push(&mut self, chunk: Vec<Commit>) -> usize {
        let mut lanes = Vec::with_capacity(chunk.len());
        for c in &chunk {
            let id = self.id(&c.hash);
            let parents: Vec<u32> = c.parents.iter().map(|p| self.id(p)).collect();
            lanes.push((id, parents));
        }
        self.graph.extend(lanes);
        let start = self.commits.len();
        let mut added = chunk.len();
        if let Some(shown) = &mut self.shown {
            added = 0;
            for (k, c) in chunk.iter().enumerate() {
                if matches(c, &self.query) {
                    shown.push(start + k);
                    added += 1;
                }
            }
        }
        for (k, c) in chunk.iter().enumerate() {
            if self.head_hash.as_deref() == Some(c.hash.as_str()) {
                self.head_index = Some(start + k);
            }
            if self.pending.as_deref() == Some(c.hash.as_str()) {
                self.pending = None;
                self.selected = Some(start + k);
            }
        }
        self.commits.extend(chunk);
        added
    }

    pub fn set_head(&mut self, hash: Option<String>) {
        self.head_index = hash
            .as_deref()
            .and_then(|h| self.commits.iter().position(|c| c.hash == h));
        self.head_hash = hash;
    }

    pub fn len(&self) -> usize {
        self.shown.as_ref().map_or(self.commits.len(), Vec::len)
    }

    pub fn index(&self, row: usize) -> Option<usize> {
        match &self.shown {
            Some(shown) => shown.get(row).copied(),
            None => (row < self.commits.len()).then_some(row),
        }
    }

    pub fn row_of(&self, index: usize) -> Option<usize> {
        match &self.shown {
            Some(shown) => shown.binary_search(&index).ok(),
            None => (index < self.commits.len()).then_some(index),
        }
    }

    pub fn hash_at(&self, row: usize) -> Option<String> {
        Some(self.commits.get(self.index(row)?)?.hash.clone())
    }

    pub fn selected_row(&self) -> Option<usize> {
        self.row_of(self.selected?)
    }

    pub fn filtered(&self) -> bool {
        self.shown.is_some()
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn set_query(&mut self, text: &str) -> bool {
        let query = text.trim().to_lowercase();
        if query == self.query {
            return false;
        }
        self.query = query;
        self.shown = (!self.query.is_empty()).then(|| {
            let q = &self.query;
            self.commits
                .iter()
                .enumerate()
                .filter(|(_, c)| matches(c, q))
                .map(|(i, _)| i)
                .collect()
        });
        true
    }
}

pub fn matches(c: &Commit, q: &str) -> bool {
    c.hash.starts_with(q)
        || c.subject.to_lowercase().contains(q)
        || c.author.to_lowercase().contains(q)
}

pub fn highlight(hay: &str, q: &str) -> Option<Range<usize>> {
    if q.is_empty() {
        return None;
    }
    let lower = hay.to_lowercase();
    if lower.len() != hay.len() {
        return None;
    }
    let start = lower.find(q)?;
    let end = start + q.len();
    (hay.is_char_boundary(start) && hay.is_char_boundary(end)).then_some(start..end)
}
