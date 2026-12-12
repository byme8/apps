use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

use super::history::{Content, FileChange, IGNORED, Known, KnownFile, Stamp, UNSEEN, Written};
use super::history_git::Sides;
use super::history_read::{Wanted, look};
use super::history_scan::Listed;

pub struct Compare<'a> {
    pub known: &'a Known,
    pub listed: BTreeMap<String, Listed>,
    pub diff: BTreeMap<String, Sides>,
    pub stamps: BTreeMap<String, Stamp>,
    pub files: BTreeMap<String, KnownFile>,
    pub pairs: Vec<FileChange>,
}

impl Compare<'_> {
    pub fn head_now(&self, path: &str) -> Option<String> {
        if let Some(l) = self.listed.get(path) {
            return l.head_blob.clone();
        }
        match self.diff.get(path) {
            Some((_, new)) => new.clone(),
            None => self.known.files.get(path)?.head_blob.clone(),
        }
    }

    fn head_before(&self, path: &str) -> Option<String> {
        match self.diff.get(path) {
            Some((old, _)) => old.clone(),
            None => self.head_now(path),
        }
    }

    fn unchanged(&self, path: &str) -> Option<&KnownFile> {
        let stamp = *self.stamps.get(path)?;
        let known = self.known.files.get(path)?;
        (!known.ignored && known.stamp.same(stamp)).then_some(known)
    }

    pub fn wanted(&self) -> Vec<Wanted> {
        self.listed
            .iter()
            .filter(|(path, _)| {
                let stamp = self.stamps.get(*path);
                !matches!(stamp, None | Some(Stamp::Nothing | Stamp::Link))
                    && self.unchanged(path).is_none()
            })
            .map(|(path, l)| Wanted {
                path: path.clone(),
                stamp: self.stamps[path],
                disk_blob: l.disk_blob.clone(),
            })
            .collect()
    }

    fn keep(&mut self, path: &str, content: Content, stamp: Stamp) {
        let head_blob = self.head_now(path);
        let file = KnownFile {
            content,
            stamp,
            head_blob,
            ignored: false,
        };
        self.files.insert(path.to_string(), file);
    }

    pub fn listed_path(
        &mut self,
        path: &str,
        read: &mut HashMap<String, (Content, Stamp)>,
        forced: &BTreeSet<String>,
    ) {
        if let Some(known) = self.unchanged(path) {
            let (content, stamp) = (known.content.clone(), known.stamp);
            return self.keep(path, content, stamp);
        }
        let (content, stamp) = read
            .remove(path)
            .unwrap_or((Content::absent(), Stamp::Nothing));
        let prior = self.known.files.get(path).filter(|f| !f.ignored);
        if let Some(prior) = prior.filter(|_| content.unreadable()) {
            let content = prior.content.clone();
            return self.keep(path, content, Stamp::Unknown);
        }
        self.keep(path, content.clone(), stamp);
        if forced.contains(path) || prior.is_some_and(|p| p.content.unreadable()) {
            return;
        }
        self.pair(path, content);
    }

    pub fn unlisted_path(&mut self, path: &str, ignored: &BTreeSet<String>) {
        let prior = self.known.files.get(path);
        if let Some(head) = self.head_now(path) {
            if self.unchanged(path).is_none() {
                self.pair(path, Content::stored(head));
            }
            return;
        }
        if self.stamps.get(path).is_none_or(|s| *s == Stamp::Nothing) {
            if prior.is_none_or(|f| !f.ignored) {
                self.pair(path, Content::absent());
            }
            return;
        }
        if let Some(prior) = prior {
            let mut file = prior.clone();
            if !file.ignored && ignored.contains(path) {
                let ids = std::mem::take(&mut file.content.ids);
                file.content = Content::missing(IGNORED, ids);
                file.ignored = true;
            }
            file.head_blob = None;
            self.files.insert(path.to_string(), file);
        }
    }

    fn pair(&mut self, path: &str, after: Content) {
        let before = match self.known.files.get(path) {
            Some(f) => f.content.clone(),
            None => Content::of_head(self.head_before(path)),
        };
        if !before.same(&after) {
            self.pairs.push(FileChange {
                path: path.to_string(),
                before,
                after,
            });
        }
    }

    pub fn changes(
        &mut self,
        exclude_changed: bool,
        touched: impl Fn(&str) -> bool,
    ) -> Vec<FileChange> {
        let rules = |c: &FileChange| c.path == ".gitignore" || c.path.ends_with("/.gitignore");
        let unignored = exclude_changed || self.pairs.iter().any(rules);
        let moved: HashSet<String> = self
            .pairs
            .iter()
            .filter(|c| c.after.is_absent())
            .flat_map(|c| c.before.ids.iter().cloned())
            .collect();
        for c in &mut self.pairs {
            let new = !self.known.files.contains_key(&c.path)
                && self.listed.get(&c.path).is_some_and(|l| l.untracked);
            if !new || !c.before.is_absent() {
                continue;
            }
            if unignored && !rules(c) {
                c.before = Content::missing(IGNORED, Vec::new());
            } else if !touched(&c.path) && !c.after.ids.iter().any(|id| moved.contains(id)) {
                c.before = Content::missing(UNSEEN, Vec::new());
            }
        }
        std::mem::take(&mut self.pairs)
    }
}

pub fn lay_over(root: &Path, files: &[Written], moved: bool, changes: &mut Vec<FileChange>) {
    let at: HashMap<String, usize> = changes
        .iter()
        .enumerate()
        .map(|(i, c)| (c.path.clone(), i))
        .collect();
    for f in files {
        let path = &f.change.path;
        if let Some(&i) = at.get(path) {
            if changes[i].before.hidden() {
                changes[i].before = f.change.before.clone();
            }
        } else if !moved && look(root, path).same(f.stamp) && !f.change.before.same(&f.change.after)
        {
            changes.push(f.change.clone());
        }
    }
    changes.sort_by(|a, b| a.path.cmp(&b.path));
}
