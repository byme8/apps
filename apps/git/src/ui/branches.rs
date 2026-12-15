use std::collections::HashSet;

use ui_kit_gpui::table::Disclosure;

use crate::git::refs::{RefInfo, Refs};

pub const ALL_KEY: &str = "all";

pub fn short_ref(rev: &str) -> &str {
    ["refs/heads/", "refs/remotes/", "refs/tags/"]
        .iter()
        .find_map(|p| rev.strip_prefix(p))
        .unwrap_or(rev)
}

#[derive(Clone)]
pub struct Leaf {
    pub rev: String,
    pub name: String,
    pub is_head: bool,
    pub ahead: u32,
    pub behind: u32,
    pub gone: bool,
    pub upstream: Option<String>,
}

impl Leaf {
    fn new(r: &RefInfo) -> Self {
        Leaf {
            rev: r.full.clone(),
            name: r.name.clone(),
            is_head: r.is_head,
            ahead: r.ahead,
            behind: r.behind,
            gone: r.upstream_gone,
            upstream: r.upstream.clone(),
        }
    }

    pub fn tracking(&self) -> Option<String> {
        if self.gone {
            return Some("gone".into());
        }
        let mut parts = Vec::new();
        if self.ahead > 0 {
            parts.push(format!("↑{}", self.ahead));
        }
        if self.behind > 0 {
            parts.push(format!("↓{}", self.behind));
        }
        (!parts.is_empty()).then(|| parts.join(" "))
    }

    pub fn tooltip(&self) -> String {
        let mut tip = self.name.clone();
        if self.is_head {
            tip.push_str("\nCurrent branch");
        }
        match (&self.upstream, self.gone) {
            (Some(up), true) => tip.push_str(&format!("\nTracks {up}, which no longer exists")),
            (Some(up), false) => tip.push_str(&format!(
                "\nTracks {up}: {} ahead, {} behind",
                self.ahead, self.behind
            )),
            _ => {}
        }
        tip
    }
}

struct Node {
    key: String,
    label: String,
    children: Vec<Node>,
    leaf: Option<Leaf>,
}

#[derive(Clone)]
pub struct BranchRow {
    pub key: String,
    pub label: String,
    pub depth: usize,
    pub disclosure: Disclosure,
    pub leaf: Option<Leaf>,
    pub section: bool,
}

pub struct BranchTree {
    roots: Vec<Node>,
}

fn folder(key: &str, label: &str) -> Node {
    Node {
        key: key.into(),
        label: label.into(),
        children: Vec::new(),
        leaf: None,
    }
}

fn insert(section: &mut Node, r: &RefInfo) {
    let parts: Vec<&str> = r.name.split('/').collect();
    let (last, dirs) = parts.split_last().unwrap_or((&"", &[]));
    let mut node = section;
    for part in dirs {
        let found = node
            .children
            .iter()
            .position(|c| c.leaf.is_none() && c.label == *part);
        let pos = match found {
            Some(p) => p,
            None => {
                let key = format!("{}/{part}", node.key);
                node.children.push(folder(&key, part));
                node.children.len() - 1
            }
        };
        node = &mut node.children[pos];
    }
    node.children.push(Node {
        key: r.full.clone(),
        label: (*last).into(),
        children: Vec::new(),
        leaf: Some(Leaf::new(r)),
    });
}

fn subtree_matches(node: &Node, q: &str) -> bool {
    node.leaf
        .as_ref()
        .is_some_and(|l| l.name.to_lowercase().contains(q))
        || node.children.iter().any(|c| subtree_matches(c, q))
}

fn walk(node: &Node, depth: usize, collapsed: &HashSet<String>, q: &str, out: &mut Vec<BranchRow>) {
    if !q.is_empty() && !subtree_matches(node, q) {
        return;
    }
    let open = !q.is_empty() || !collapsed.contains(&node.key);
    let disclosure = match (&node.leaf, open) {
        (Some(_), _) => Disclosure::Leaf,
        (None, true) => Disclosure::Expanded,
        (None, false) => Disclosure::Collapsed,
    };
    out.push(BranchRow {
        key: node.key.clone(),
        label: node.label.clone(),
        depth,
        disclosure,
        leaf: node.leaf.clone(),
        section: depth == 0,
    });
    if node.leaf.is_none() && open {
        for child in &node.children {
            walk(child, depth + 1, collapsed, q, out);
        }
    }
}

impl BranchTree {
    pub fn new(refs: &Refs, flow_order: &[String]) -> Self {
        let mut flow = folder("flow", "Flow");
        let mut local = folder("local", "Local");
        let mut remote = folder("remote", "Remote");
        let mut tags = folder("tags", "Tags");
        for name in flow_order {
            if let Some(r) = refs.locals.iter().find(|r| &r.name == name) {
                flow.children.push(Node {
                    key: r.full.clone(),
                    label: r.name.clone(),
                    children: Vec::new(),
                    leaf: Some(Leaf::new(r)),
                });
            }
        }
        refs.locals
            .iter()
            .filter(|r| !flow_order.contains(&r.name))
            .for_each(|r| insert(&mut local, r));
        refs.remotes.iter().for_each(|r| insert(&mut remote, r));
        refs.tags.iter().for_each(|r| insert(&mut tags, r));
        BranchTree {
            roots: vec![flow, local, remote, tags],
        }
    }

    pub fn rows(&self, collapsed: &HashSet<String>, filter: &str) -> Vec<BranchRow> {
        let q = filter.trim().to_lowercase();
        let mut out = Vec::new();
        if q.is_empty() {
            out.push(BranchRow {
                key: ALL_KEY.into(),
                label: "All branches".into(),
                depth: 0,
                disclosure: Disclosure::Leaf,
                leaf: None,
                section: false,
            });
        }
        for root in self.roots.iter().filter(|r| !r.children.is_empty()) {
            walk(root, 0, collapsed, &q, &mut out);
        }
        out
    }
}
