use ui_kit_gpui::table::Disclosure;

use super::Model;
use crate::sample::Process;
use crate::tree::VisibleRow;

#[derive(Default)]
pub struct Filter {
    pub needle: String,
    pub hits: Vec<bool>,
    pub count: usize,
}

impl Filter {
    pub fn active(&self) -> bool {
        !self.needle.is_empty()
    }
}

pub fn matches(needle: &str, p: &Process) -> bool {
    p.name.to_lowercase().contains(needle)
        || p.id.pid.to_string().contains(needle)
        || p.command.to_lowercase().contains(needle)
}

pub struct Kept {
    keep: Vec<bool>,
    branch: Vec<bool>,
}

impl Kept {
    pub fn new(
        hits: &[bool],
        in_section: impl Fn(usize) -> bool,
        parent: impl Fn(usize) -> Option<usize>,
    ) -> Kept {
        let mut keep = vec![false; hits.len()];
        let mut branch = vec![false; hits.len()];
        for i in (0..hits.len()).filter(|&i| hits[i] && in_section(i)) {
            let mut node = i;
            keep[node] = true;
            while let Some(up) = parent(node) {
                branch[up] = true;
                if keep[up] {
                    break;
                }
                keep[up] = true;
                node = up;
            }
        }
        Kept { keep, branch }
    }

    pub fn keeps(&self, node: usize) -> bool {
        self.keep.get(node).copied().unwrap_or(false)
    }

    pub fn apply(&self, hits: &[bool], rows: Vec<VisibleRow>) -> Vec<(VisibleRow, bool)> {
        rows.into_iter()
            .filter(|r| self.keep[r.node])
            .map(|mut r| {
                if !self.branch[r.node] {
                    r.disclosure = Disclosure::Leaf;
                }
                (r, !hits[r.node])
            })
            .collect()
    }
}

impl Model {
    pub fn set_filter(&mut self, text: &str) -> bool {
        let needle = text.trim().to_lowercase();
        if needle == self.filter.needle {
            return false;
        }
        self.filter.needle = needle;
        self.refilter();
        self.refresh_rows();
        true
    }

    pub fn filter_active(&self) -> bool {
        self.filter.active()
    }

    pub fn filter_count(&self) -> usize {
        self.filter.count
    }

    pub fn group_shown(&self, index: usize) -> usize {
        self.group_hits.get(index).copied().unwrap_or(0)
    }

    pub(super) fn refilter(&mut self) {
        let f = &mut self.filter;
        f.hits = if f.active() {
            self.tree
                .nodes
                .iter()
                .map(|p| matches(&f.needle, p))
                .collect()
        } else {
            Vec::new()
        };
        f.count = f.hits.iter().filter(|&&h| h).count();
        self.group_hits = self
            .members
            .iter()
            .map(|m| {
                (0..f.hits.len())
                    .filter(|&i| f.hits[i] && m.contains(i))
                    .count()
            })
            .collect();
    }
}
