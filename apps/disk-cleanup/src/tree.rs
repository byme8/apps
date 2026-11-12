//! In-memory tree of scanned file-system entries, stored in an arena so that
//! nodes can be referenced by stable ids from the UI.

#[cfg(test)]
use std::path::Path;
use std::path::PathBuf;
use std::time::SystemTime;

use crate::scanner::ScanNode;

pub type NodeId = usize;

#[derive(Debug, Clone)]
pub struct Node {
    pub name: String,
    pub parent: Option<NodeId>,
    /// Children sorted by size, largest first.
    pub children: Vec<NodeId>,
    pub is_dir: bool,
    /// Total size in bytes (recursive for directories).
    pub size: u64,
    /// Number of files in this subtree (1 for a file).
    pub files: u64,
    /// Number of directories in this subtree, excluding itself.
    pub dirs: u64,
    pub modified: Option<SystemTime>,
    /// The directory (or something inside it) could not be read completely.
    pub error: bool,
    /// Node was deleted / replaced and is no longer reachable.
    pub removed: bool,
}

pub struct Tree {
    pub nodes: Vec<Node>,
    pub root: NodeId,
    /// Absolute path of the root node.
    pub root_path: PathBuf,
}

impl Tree {
    pub fn from_scan(root_path: PathBuf, scan: ScanNode) -> Self {
        let mut tree = Tree {
            nodes: Vec::new(),
            root: 0,
            root_path,
        };
        tree.root = tree.insert(scan, None);
        tree
    }

    fn insert(&mut self, scan: ScanNode, parent: Option<NodeId>) -> NodeId {
        let id = self.nodes.len();
        self.nodes.push(Node {
            name: scan.name,
            parent,
            children: Vec::new(),
            is_dir: scan.is_dir,
            size: scan.size,
            files: scan.files,
            dirs: scan.dirs,
            modified: scan.modified,
            error: scan.error,
            removed: false,
        });
        let mut children: Vec<NodeId> = scan
            .children
            .into_iter()
            .map(|c| self.insert(c, Some(id)))
            .collect();
        self.sort_ids(&mut children);
        self.nodes[id].children = children;
        id
    }

    fn sort_ids(&self, ids: &mut [NodeId]) {
        ids.sort_by(|&a, &b| {
            let (a, b) = (&self.nodes[a], &self.nodes[b]);
            b.size
                .cmp(&a.size)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
    }

    pub fn get(&self, id: NodeId) -> &Node {
        &self.nodes[id]
    }

    /// Whether `id` still exists in the tree.
    pub fn is_alive(&self, id: NodeId) -> bool {
        id < self.nodes.len() && !self.nodes[id].removed
    }

    pub fn path(&self, id: NodeId) -> PathBuf {
        let mut parts = Vec::new();
        let mut cur = id;
        while let Some(parent) = self.nodes[cur].parent {
            parts.push(self.nodes[cur].name.as_str());
            cur = parent;
        }
        let mut path = self.root_path.clone();
        for p in parts.iter().rev() {
            path.push(p);
        }
        path
    }

    /// Chain of ids from the root down to `id` (inclusive).
    pub fn ancestry(&self, id: NodeId) -> Vec<NodeId> {
        let mut chain = vec![id];
        let mut cur = id;
        while let Some(p) = self.nodes[cur].parent {
            chain.push(p);
            cur = p;
        }
        chain.reverse();
        chain
    }

    /// Whether `ancestor` is `id` or one of its ancestors.
    pub fn is_ancestor_or_self(&self, ancestor: NodeId, id: NodeId) -> bool {
        let mut cur = Some(id);
        while let Some(c) = cur {
            if c == ancestor {
                return true;
            }
            cur = self.nodes[c].parent;
        }
        false
    }

    /// Find a node by absolute path, if it is part of the tree.
    #[cfg(test)]
    pub fn find(&self, path: &Path) -> Option<NodeId> {
        let rel = path.strip_prefix(&self.root_path).ok()?;
        let mut cur = self.root;
        for comp in rel.components() {
            let name = comp.as_os_str().to_string_lossy();
            cur = *self.nodes[cur]
                .children
                .iter()
                .find(|&&c| self.nodes[c].name == name)?;
        }
        Some(cur)
    }

    /// Apply a size/count delta to every ancestor of `id` and re-sort siblings.
    fn propagate(&mut self, id: NodeId, size: i128, files: i128, dirs: i128) {
        let mut cur = self.nodes[id].parent;
        while let Some(p) = cur {
            let n = &mut self.nodes[p];
            n.size = (n.size as i128 + size).max(0) as u64;
            n.files = (n.files as i128 + files).max(0) as u64;
            n.dirs = (n.dirs as i128 + dirs).max(0) as u64;
            let mut kids = std::mem::take(&mut self.nodes[p].children);
            self.sort_ids(&mut kids);
            self.nodes[p].children = kids;
            cur = self.nodes[p].parent;
        }
    }

    fn mark_removed(&mut self, id: NodeId) {
        let mut stack = vec![id];
        while let Some(n) = stack.pop() {
            self.nodes[n].removed = true;
            stack.extend(self.nodes[n].children.iter().copied());
        }
    }

    /// Remove a node (after it was deleted on disk). Returns false for the root.
    pub fn remove(&mut self, id: NodeId) -> bool {
        let Some(parent) = self.nodes[id].parent else {
            return false;
        };
        if self.nodes[id].removed {
            return false;
        }
        let n = &self.nodes[id];
        let (size, files, dirs) = (
            n.size as i128,
            n.files as i128,
            n.dirs as i128 + n.is_dir as i128,
        );
        self.nodes[parent].children.retain(|&c| c != id);
        self.propagate(id, -size, -files, -dirs);
        self.mark_removed(id);
        true
    }

    /// Replace the contents of `id` with a fresh scan of the same path.
    pub fn graft(&mut self, id: NodeId, scan: ScanNode) {
        let old = self.nodes[id].clone();
        for c in old.children.clone() {
            self.mark_removed(c);
        }
        let new_children: Vec<NodeId> = {
            let mut v: Vec<NodeId> = scan
                .children
                .into_iter()
                .map(|c| self.insert(c, Some(id)))
                .collect();
            self.sort_ids(&mut v);
            v
        };
        let n = &mut self.nodes[id];
        n.children = new_children;
        n.is_dir = scan.is_dir;
        n.size = scan.size;
        n.files = scan.files;
        n.dirs = scan.dirs;
        n.modified = scan.modified;
        n.error = scan.error;
        self.propagate(
            id,
            scan.size as i128 - old.size as i128,
            scan.files as i128 - old.files as i128,
            scan.dirs as i128 - old.dirs as i128,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str, size: u64) -> ScanNode {
        ScanNode {
            name: name.into(),
            is_dir: false,
            size,
            files: 1,
            dirs: 0,
            modified: None,
            error: false,
            children: vec![],
        }
    }

    fn dir(name: &str, children: Vec<ScanNode>) -> ScanNode {
        let mut d = ScanNode {
            name: name.into(),
            is_dir: true,
            size: 0,
            files: 0,
            dirs: 0,
            modified: None,
            error: false,
            children,
        };
        d.recompute_totals();
        d
    }

    fn sample() -> Tree {
        let root = dir(
            "root",
            vec![
                file("small.txt", 10),
                dir(
                    "a",
                    vec![file("big.bin", 1000), dir("b", vec![file("x", 5)])],
                ),
                file("mid.txt", 100),
            ],
        );
        Tree::from_scan(PathBuf::from("/root"), root)
    }

    #[test]
    fn totals_and_sorting() {
        let t = sample();
        let root = t.get(t.root);
        assert_eq!(root.size, 1115);
        assert_eq!(root.files, 4);
        assert_eq!(root.dirs, 2);
        let names: Vec<_> = root
            .children
            .iter()
            .map(|&c| t.get(c).name.as_str())
            .collect();
        assert_eq!(names, ["a", "mid.txt", "small.txt"]);
    }

    #[test]
    fn paths_and_find() {
        let t = sample();
        let b = t.find(Path::new("/root/a/b")).unwrap();
        assert_eq!(t.get(b).name, "b");
        assert_eq!(t.path(b), PathBuf::from("/root/a/b"));
        assert_eq!(t.ancestry(b).len(), 3);
    }

    #[test]
    fn remove_updates_ancestors_in_memory_only() {
        let mut t = sample();
        let big = t.find(Path::new("/root/a/big.bin")).unwrap();
        assert!(t.remove(big));
        assert!(!t.is_alive(big));
        assert_eq!(t.get(t.root).size, 115);
        assert_eq!(t.get(t.root).files, 3);
        // "a" now only 5 bytes, so it sorts after mid.txt and small.txt
        let names: Vec<_> = t
            .get(t.root)
            .children
            .iter()
            .map(|&c| t.get(c).name.as_str())
            .collect();
        assert_eq!(names, ["mid.txt", "small.txt", "a"]);

        let a = t.find(Path::new("/root/a")).unwrap();
        let b = t.find(Path::new("/root/a/b")).unwrap();
        assert!(t.remove(a));
        assert!(!t.is_alive(b));
        assert_eq!(t.get(t.root).dirs, 0);
        assert_eq!(t.get(t.root).size, 110);
        assert!(!t.remove(t.root));
    }

    #[test]
    fn graft_replaces_subtree() {
        let mut t = sample();
        let a = t.find(Path::new("/root/a")).unwrap();
        t.graft(a, dir("a", vec![file("new", 7)]));
        assert_eq!(t.get(a).size, 7);
        assert_eq!(t.get(t.root).size, 117);
        assert_eq!(t.get(t.root).dirs, 1);
        assert!(t.find(Path::new("/root/a/big.bin")).is_none());
    }
}
