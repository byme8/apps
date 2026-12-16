use std::collections::HashSet;
use std::path::{Component, Path};

use crate::recent::Recent;

pub const SEP: &str = if cfg!(windows) { "\\" } else { "/" };

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Row {
    Folder {
        key: String,
        shown: String,
        label: String,
        depth: usize,
        open: bool,
        parent: Option<String>,
    },
    Leaf {
        index: usize,
        depth: usize,
        parent: String,
    },
}

impl Row {
    pub fn parent(&self) -> Option<&str> {
        match self {
            Row::Folder { parent, .. } => parent.as_deref(),
            Row::Leaf { parent, .. } => Some(parent),
        }
    }

    pub fn depth(&self) -> usize {
        match self {
            Row::Folder { depth, .. } | Row::Leaf { depth, .. } => *depth,
        }
    }
}

enum Child {
    Folder(Node),
    Leaf(usize),
}

#[derive(Default)]
struct Node {
    name: String,
    id: String,
    children: Vec<Child>,
}

struct Seg {
    name: String,
    id: String,
}

fn fold(s: &str) -> String {
    if cfg!(windows) {
        s.to_lowercase()
    } else {
        s.to_owned()
    }
}

fn parts(path: &Path) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    let (mut rooted, mut prefixed) = (false, false);
    for c in path.components() {
        match c {
            Component::Prefix(p) => {
                prefixed = true;
                parts.push(p.as_os_str().to_string_lossy().into_owned());
            }
            Component::RootDir => rooted = true,
            Component::CurDir => {}
            Component::ParentDir => parts.push("..".into()),
            Component::Normal(n) => parts.push(n.to_string_lossy().into_owned()),
        }
    }
    if rooted && !prefixed {
        match parts.first_mut() {
            Some(first) => *first = format!("{SEP}{first}"),
            None => parts.push(SEP.into()),
        }
    }
    parts
}

fn segments(folder: &Path, home: Option<&Path>) -> Vec<Seg> {
    let mut parts = parts(folder);
    let home_parts = home.map(self::parts).unwrap_or_default();
    let under_home = !home_parts.is_empty()
        && parts.len() >= home_parts.len()
        && parts
            .iter()
            .zip(&home_parts)
            .all(|(a, b)| fold(a) == fold(b));
    let mut segs = Vec::new();
    if under_home {
        parts = parts.split_off(home_parts.len());
        let id = home_parts.iter().map(|p| fold(p)).collect::<Vec<_>>();
        segs.push(Seg {
            name: "~".into(),
            id: id.join(SEP),
        });
    }
    for part in parts {
        let id = match segs.last() {
            Some(prev) => format!("{}{SEP}{}", prev.id, fold(&part)),
            None => fold(&part),
        };
        segs.push(Seg { name: part, id });
    }
    segs
}

fn insert(node: &mut Node, path: &[Seg], index: usize) {
    let Some((head, rest)) = path.split_first() else {
        node.children.push(Child::Leaf(index));
        return;
    };
    let at = node
        .children
        .iter()
        .position(|c| matches!(c, Child::Folder(n) if n.id == head.id));
    let at = at.unwrap_or_else(|| {
        node.children.push(Child::Folder(Node {
            name: head.name.clone(),
            id: head.id.clone(),
            children: Vec::new(),
        }));
        node.children.len() - 1
    });
    if let Child::Folder(n) = &mut node.children[at] {
        insert(n, rest, index);
    }
}

pub fn matches(r: &Recent, query: &str) -> bool {
    query.is_empty()
        || r.name().to_lowercase().contains(query)
        || r.shown().to_lowercase().contains(query)
}

pub fn rows(
    recent: &[Recent],
    home: Option<&Path>,
    query: &str,
    closed: &HashSet<String>,
) -> Vec<Row> {
    let query = query.trim().to_lowercase();
    let mut root = Node::default();
    for (i, r) in recent.iter().enumerate() {
        if matches(r, &query) {
            let folder = r.path.parent().unwrap_or(Path::new(""));
            insert(&mut root, &segments(folder, home), i);
        }
    }
    let mut out = Vec::new();
    let flat = Flatten {
        closed,
        searching: !query.is_empty(),
    };
    for child in root.children {
        flat.child(child, None, 0, &mut out);
    }
    out
}

struct Flatten<'a> {
    closed: &'a HashSet<String>,
    searching: bool,
}

impl Flatten<'_> {
    fn child(&self, child: Child, parent: Option<(&str, &str)>, depth: usize, out: &mut Vec<Row>) {
        let mut node = match child {
            Child::Leaf(index) => {
                out.push(Row::Leaf {
                    index,
                    depth,
                    parent: parent.map(|p| p.0).unwrap_or_default().to_owned(),
                });
                return;
            }
            Child::Folder(node) => node,
        };
        let mut label = node.name.clone();
        while node.children.len() == 1 && matches!(node.children[0], Child::Folder(_)) {
            let Some(Child::Folder(next)) = node.children.pop() else {
                break;
            };
            label = format!("{label}{SEP}{}", next.name);
            node = next;
        }
        let key = node.id.clone();
        let shown = match parent {
            Some((_, p)) => format!("{p}{SEP}{label}"),
            None => label.clone(),
        };
        let open = self.searching || !self.closed.contains(&key);
        out.push(Row::Folder {
            key: key.clone(),
            shown: shown.clone(),
            label,
            depth,
            open,
            parent: parent.map(|p| p.0.to_owned()),
        });
        if open {
            for c in node.children {
                self.child(c, Some((&key, &shown)), depth + 1, out);
            }
        }
    }
}
