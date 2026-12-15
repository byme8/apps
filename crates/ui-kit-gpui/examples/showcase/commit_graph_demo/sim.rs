use std::collections::BTreeMap;

#[derive(Default)]
pub struct History {
    pub parents: Vec<Vec<u32>>,
    pub subjects: Vec<String>,
    heads: BTreeMap<String, u32>,
}

impl History {
    fn add(&mut self, branch: &str, parents: Vec<u32>, subject: String) -> u32 {
        let id = self.parents.len() as u32;
        self.parents.push(parents);
        self.subjects.push(subject);
        self.heads.insert(branch.to_owned(), id);
        id
    }

    fn head(&self, branch: &str) -> u32 {
        self.heads[branch]
    }

    fn commit(&mut self, branch: &str, subject: &str) {
        let parents = self.heads.get(branch).copied().into_iter().collect();
        self.add(branch, parents, subject.to_owned());
    }

    fn branch(&mut self, new: &str, from: &str) {
        let at = self.head(from);
        self.heads.insert(new.to_owned(), at);
    }

    fn merge(&mut self, into: &str, from: &[&str]) {
        let mut parents = vec![self.head(into)];
        for id in from.iter().map(|b| self.head(b)) {
            if !parents.contains(&id) {
                parents.push(id);
            }
        }
        let names: Vec<String> = from.iter().map(|b| format!("'{b}'")).collect();
        let subject = format!("Merge branch {} into {into}", names.join(", "));
        self.add(into, parents, subject);
    }

    fn forget(&mut self, branch: &str) {
        self.heads.remove(branch);
    }

    pub fn labels(&self) -> Vec<(u32, String)> {
        let mut at: BTreeMap<u32, Vec<&str>> = BTreeMap::new();
        for (name, &id) in &self.heads {
            at.entry(id).or_default().push(name);
        }
        at.into_iter()
            .map(|(id, names)| (id, names.join(", ")))
            .collect()
    }

    pub fn head_of(&self, branch: &str) -> Option<u32> {
        self.heads.get(branch).copied()
    }
}

pub fn realistic() -> History {
    let mut h = History::default();
    h.commit("main", "Initial commit");
    h.commit("main", "Add build script");
    h.commit("main", "Add README");
    h.branch("release/1.x", "main");
    h.commit("release/1.x", "Release 1.0");
    h.branch("feature/search", "main");
    h.commit("feature/search", "Add search field");
    h.commit("main", "Fix typo in README");
    h.commit("feature/search", "Filter commits by message");
    h.branch("feature/diff", "main");
    h.commit("feature/diff", "Add diff view skeleton");
    h.commit("feature/search", "Filter commits by author");
    h.commit("release/1.x", "Fix crash on an empty repository");
    h.commit("feature/diff", "Side-by-side layout");
    h.merge("main", &["feature/search"]);
    h.forget("feature/search");
    h.merge("feature/diff", &["main"]);
    h.commit("feature/diff", "Intra-line highlights");
    h.merge("main", &["release/1.x"]);
    h.commit("main", "Bump version to 1.1");
    h.merge("main", &["feature/diff"]);
    h.forget("feature/diff");
    for t in ["topic/icons", "topic/fonts", "topic/keys"] {
        h.branch(t, "main");
    }
    h.commit("topic/icons", "Redraw toolbar icons");
    h.commit("topic/fonts", "Use the suite body font");
    h.commit("release/1.x", "Release 1.1");
    h.commit("topic/keys", "Bind F5 to refresh");
    h.commit("topic/fonts", "Tune monospace size");
    h.merge("main", &["topic/icons", "topic/fonts", "topic/keys"]);
    for t in ["topic/icons", "topic/fonts", "topic/keys"] {
        h.forget(t);
    }
    h.branch("left", "main");
    h.branch("right", "main");
    h.commit("left", "Cache ref lookups");
    h.commit("right", "Read refs in one call");
    let (l, r) = (h.head("left"), h.head("right"));
    h.add("left", vec![l, r], "Merge branch 'right' into left".into());
    h.add("right", vec![r, l], "Merge branch 'left' into right".into());
    h.commit("left", "Drop the old ref reader");
    h.commit("right", "Measure ref load time");
    h.merge("main", &["left"]);
    h.merge("main", &["right"]);
    h.forget("left");
    h.forget("right");
    h.commit("release/1.x", "Fix path quoting on Windows");
    h.commit("main", "Update changelog");
    h.branch("feature/blame", "main");
    h.commit("feature/blame", "Blame view, first pass");
    h.merge("main", &["release/1.x"]);
    h.commit("feature/blame", "Blame: group lines by commit");
    h.commit("main", "Prepare 1.2");
    h.commit("release/1.x", "Backport the quoting fix test");
    h.commit("main", "Release 1.2");
    h
}

pub fn generated(count: usize) -> History {
    let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut next = move |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % n as u64) as usize
    };
    let mut h = History::default();
    let mut open: Vec<String> = Vec::new();
    let mut made = 0;
    h.commit("main", "Initial commit");
    while h.parents.len() < count {
        let roll = next(100);
        if roll < 5 && open.len() < 24 {
            made += 1;
            let name = format!("topic-{made}");
            let from = if open.is_empty() || next(3) > 0 {
                "main".to_owned()
            } else {
                open[next(open.len())].clone()
            };
            h.branch(&name, &from);
            open.push(name);
        } else if roll < 9 && !open.is_empty() {
            let name = open.swap_remove(next(open.len()));
            h.merge("main", &[&name]);
            h.forget(&name);
        } else if roll < 10 && open.len() > 2 {
            let a = open.swap_remove(next(open.len()));
            let b = open.swap_remove(next(open.len()));
            h.merge("main", &[&a, &b]);
            h.forget(&a);
            h.forget(&b);
        } else if roll < 11 && !open.is_empty() {
            let name = open[next(open.len())].clone();
            h.merge(&name, &["main"]);
        } else if open.is_empty() || next(10) < 3 {
            let n = h.parents.len();
            h.commit("main", &format!("Change {n} on main"));
        } else {
            let name = open[next(open.len())].clone();
            let n = h.parents.len();
            h.commit(&name, &format!("Change {n} on {name}"));
        }
    }
    h
}
