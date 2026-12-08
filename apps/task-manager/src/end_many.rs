use std::cmp::Reverse;
use std::collections::HashSet;

use gpui::{SharedString, Window};

use crate::end_actions::Target;
use crate::model::{Hidden, RowKey};
use crate::sample::Identity;
use crate::shell::Shell;
use crate::tree::Tree;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EndKind {
    Task,
    Tree,
    Group,
}

impl EndKind {
    pub fn action(self) -> &'static str {
        match self {
            EndKind::Task => "End task",
            EndKind::Tree => "End process tree",
            EndKind::Group => "End group",
        }
    }
}

pub type Resolved = Option<(EndKind, String, Vec<Target>)>;

pub fn end_order(mut targets: Vec<Target>) -> Vec<(Identity, SharedString)> {
    targets.reverse();
    targets.sort_by_key(|t| Reverse(t.depth));
    targets.into_iter().map(|t| (t.id, t.name)).collect()
}

pub fn many_title(processes: usize, children: usize) -> String {
    match children {
        0 => format!("End {processes} processes?"),
        1 => format!("End {processes} processes and their child process?"),
        n => format!("End {processes} processes and their {n} child processes?"),
    }
}

pub fn hidden_line(h: Hidden) -> Option<String> {
    let n = h.filtered + h.collapsed;
    let verb = if n == 1 { "is" } else { "are" };
    let why = match (h.filtered, h.collapsed) {
        (0, 0) => return None,
        (_, 0) => "by the filter",
        (0, _) => "in collapsed rows",
        _ => "by the filter or in collapsed rows",
    };
    Some(format!("{n} of these {verb} hidden {why}."))
}

pub fn end_set(tree: &Tree, ids: &[Identity], whole: bool) -> (Vec<(usize, usize)>, usize) {
    let picked: HashSet<Identity> = ids.iter().copied().collect();
    let mut inside: Option<usize> = None;
    let mut nodes = Vec::new();
    let mut chosen_count = 0;
    for r in tree.flatten(&Default::default()) {
        if inside.is_some_and(|d| r.depth <= d) {
            inside = None;
        }
        let chosen = picked.contains(&tree.nodes[r.node].id);
        chosen_count += usize::from(chosen);
        if chosen || inside.is_some() {
            nodes.push((r.node, r.depth));
        }
        if chosen && whole && inside.is_none() {
            inside = Some(r.depth);
        }
    }
    (nodes, chosen_count)
}

impl Shell {
    pub fn multi_selected(&self, key: RowKey) -> Option<Vec<Identity>> {
        if !matches!(key, RowKey::Process(..)) || !self.model.is_selected(key) {
            return None;
        }
        let ids = self.model.selected_processes();
        (ids.len() > 1).then_some(ids)
    }

    pub fn end_key_live(&self, window: &Window) -> Option<RowKey> {
        let focus = self.selected_key_live(window)?;
        if self.model.is_selected(focus) {
            return Some(focus);
        }
        let header = matches!(focus, RowKey::Header(_)).then_some(focus);
        self.model.any_selected().or(header)
    }

    pub fn cursor_kept(&self, targets: &[Target]) -> bool {
        let focus = self
            .model
            .selected_index()
            .and_then(|i| self.model.key_at(i));
        match focus {
            Some(key @ RowKey::Process(_, id)) => {
                !self.model.is_selected(key) && !targets.iter().any(|t| t.id == id)
            }
            Some(key @ RowKey::Header(_)) => !self.model.is_selected(key),
            None => false,
        }
    }

    pub fn resolve_many(&self, ids: &[Identity], kind: EndKind) -> Resolved {
        let (nodes, chosen_count) = end_set(&self.model.tree, ids, kind == EndKind::Tree);
        if chosen_count == 0 {
            return None;
        }
        let children = nodes.len() - chosen_count;
        let kind = if children == 0 {
            EndKind::Task
        } else {
            EndKind::Tree
        };
        let targets = nodes.into_iter().map(|(n, d)| self.target(n, d)).collect();
        Some((kind, many_title(chosen_count, children), targets))
    }
}
