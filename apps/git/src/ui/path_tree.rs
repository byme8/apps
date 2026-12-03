use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node {
    Folder {
        key: String,
        name: String,
        depth: usize,
        open: bool,
    },
    Leaf {
        index: usize,
        depth: usize,
    },
}

#[derive(Default)]
struct Dir<'a> {
    dirs: BTreeMap<&'a str, Dir<'a>>,
    files: Vec<usize>,
}

struct Emit<'a> {
    paths: &'a [&'a str],
    collapsed: &'a HashSet<String>,
    out: Vec<Node>,
}

impl Emit<'_> {
    fn dir(&mut self, dir: &Dir, prefix: &str, depth: usize) {
        let mut dirs: Vec<(&&str, &Dir)> = dir.dirs.iter().collect();
        dirs.sort_by_key(|(name, _)| name.to_lowercase());
        for (name, sub) in dirs {
            let (mut label, mut node) = (name.to_string(), sub);
            while node.files.is_empty() && node.dirs.len() == 1 {
                let (next, child) = node.dirs.iter().next().expect("one entry");
                label = format!("{label}/{next}");
                node = child;
            }
            let key = format!("{prefix}{label}/");
            let open = !self.collapsed.contains(&key);
            self.out.push(Node::Folder {
                key: key.clone(),
                name: label,
                depth,
                open,
            });
            if open {
                self.dir(node, &key, depth + 1);
            }
        }
        let mut files = dir.files.clone();
        files.sort_by_key(|&i| self.paths[i].to_lowercase());
        self.out
            .extend(files.into_iter().map(|index| Node::Leaf { index, depth }));
    }
}

pub fn leaf_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

pub fn flatten(paths: &[&str], key_prefix: &str, collapsed: &HashSet<String>) -> Vec<Node> {
    let mut root = Dir::default();
    for (i, path) in paths.iter().enumerate() {
        let mut parts: Vec<&str> = path.split('/').collect();
        parts.pop();
        let mut dir = &mut root;
        for part in parts {
            dir = dir.dirs.entry(part).or_default();
        }
        dir.files.push(i);
    }
    let mut emit = Emit {
        paths,
        collapsed,
        out: Vec::new(),
    };
    emit.dir(&root, key_prefix, 0);
    emit.out
}
