use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap, HashSet};

use harness_remote::wire::{Fact, Mark};

use super::{Listed, ThreadMark, ThreadRow, ThreadSection};

struct Tree<'a> {
    used: u64,
    branches: Vec<(u32, &'a Fact)>,
}

impl<'a> Tree<'a> {
    fn root(&self) -> &'a Fact {
        self.branches[0].1
    }
}

fn mark(mark: Mark) -> ThreadMark {
    match mark {
        Mark::None | Mark::Unknown => ThreadMark::None,
        Mark::Finished => ThreadMark::Finished,
        Mark::Working => ThreadMark::Working,
        Mark::Held => ThreadMark::Held,
        Mark::Failed => ThreadMark::Failed,
        Mark::Asking => ThreadMark::Asking,
        Mark::Waiting => ThreadMark::Waiting,
    }
}

fn last_part(path: &str) -> &str {
    let mut parts = path.rsplit(['/', '\\']);
    parts.find(|part| !part.is_empty()).unwrap_or(path)
}

fn grown<'a>(
    root: &'a Fact,
    below: &BTreeMap<u64, Vec<&'a Fact>>,
    seen: &mut HashSet<u64>,
) -> Tree<'a> {
    let mut used = 0;
    let mut branches = Vec::new();
    let mut left = vec![(0, root)];
    while let Some((level, fact)) = left.pop() {
        if !seen.insert(fact.thread) {
            continue;
        }
        used = used.max(fact.used);
        branches.push((level, fact));
        let children = below.get(&fact.thread).into_iter().flatten().rev();
        left.extend(children.map(|child| (level + 1, *child)));
    }
    Tree { used, branches }
}

impl Listed {
    fn trees(&self) -> Vec<Tree<'_>> {
        let mut below: BTreeMap<u64, Vec<&Fact>> = BTreeMap::new();
        let mut roots = Vec::new();
        for fact in self.facts.values() {
            match fact.parent.filter(|parent| self.facts.contains_key(parent)) {
                Some(parent) => below.entry(parent).or_default().push(fact),
                None => roots.push(fact),
            }
        }
        let mut seen = HashSet::new();
        let mut trees = Vec::new();
        for root in roots.into_iter().chain(self.facts.values()) {
            if !seen.contains(&root.thread) {
                trees.push(grown(root, &below, &mut seen));
            }
        }
        trees.sort_by_key(|tree| Reverse((tree.used, tree.root().thread)));
        trees
    }

    fn folder_name<'a>(&'a self, path: &'a str) -> &'a str {
        let known = self.folders.iter().find(|folder| folder.path == path);
        known.map_or_else(|| last_part(path), |folder| &folder.name)
    }

    fn row(&self, fact: &Fact, level: u32, is_named: bool) -> ThreadRow {
        let agent = self.agents.iter().find(|agent| agent.id == fact.agent);
        ThreadRow {
            number: fact.thread,
            title: fact.title.clone(),
            agent: agent.map_or(&fact.agent, |agent| &agent.name).clone(),
            folder: is_named.then(|| self.folder_name(&fact.folder).to_owned()),
            mark: mark(fact.mark),
            used: self.in_our_clock(fact.used),
            unavailable: fact.unavailable.clone(),
            level,
        }
    }

    fn rows(&self, tree: &Tree<'_>, is_in_group: bool) -> Vec<ThreadRow> {
        let home = &tree.root().folder;
        let row = |(level, fact): &(u32, &Fact)| {
            self.row(fact, *level, is_in_group || fact.folder != *home)
        };
        tree.branches.iter().map(row).collect()
    }

    pub fn sections(&self) -> Vec<ThreadSection> {
        let mut in_groups: HashMap<u64, Vec<ThreadRow>> = HashMap::new();
        let mut in_folders: BTreeMap<&str, Vec<ThreadRow>> = BTreeMap::new();
        for tree in self.trees() {
            let root = tree.root();
            let is_known = |id: &u64| self.groups.iter().any(|group| group.id == *id);
            let group = root.group.filter(is_known);
            let rows = self.rows(&tree, group.is_some());
            match group {
                Some(group) => in_groups.entry(group).or_default().extend(rows),
                None => in_folders.entry(&root.folder).or_default().extend(rows),
            }
        }
        let groups = self.groups.iter().filter_map(|group| {
            Some(ThreadSection {
                id: format!("g:{}", group.id),
                name: group.name.clone(),
                is_group: true,
                threads: in_groups.remove(&group.id)?,
            })
        });
        let mut sections: Vec<ThreadSection> = groups.collect();
        let folder = |path: &str, threads| ThreadSection {
            id: format!("f:{path}"),
            name: self.folder_name(path).to_owned(),
            is_group: false,
            threads,
        };
        for known in &self.folders {
            if let Some(threads) = in_folders.remove(known.path.as_str()) {
                sections.push(folder(&known.path, threads));
            }
        }
        sections.extend(
            in_folders
                .into_iter()
                .map(|(path, rows)| folder(path, rows)),
        );
        sections
    }
}
