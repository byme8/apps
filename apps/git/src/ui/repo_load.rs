use std::path::{Path, PathBuf};

use gpui::{AppContext, Context};

use super::branches::{ALL_KEY, BranchTree};
use super::shell::{Shell, View};
use crate::git::log::LogScope;
use crate::git::refs::{self, Refs};
use crate::git::repo::{self, Head};

struct Meta {
    head: Head,
    refs: Refs,
}

fn read_meta(root: &Path) -> Meta {
    Meta {
        head: repo::head(root).unwrap_or_default(),
        refs: refs::list(root).unwrap_or_default(),
    }
}

pub fn scope_for(key: &str) -> LogScope {
    if key == ALL_KEY {
        LogScope::All
    } else {
        LogScope::Revs(vec![key.to_string()])
    }
}

impl Shell {
    pub fn open_path(&mut self, path: PathBuf, explicit: bool, cx: &mut Context<Self>) {
        self.opening = true;
        let shown = path.display().to_string();
        let found = cx.background_spawn(async move { repo::discover(&path) });
        cx.spawn(async move |this, cx| {
            let found = found.await;
            let _ = this.update(cx, |shell, cx| {
                shell.opening = false;
                match found {
                    Ok(root) => shell.open_repo(root, cx),
                    Err(_) if explicit => {
                        shell.repo_error =
                            Some(format!("{shown} is not inside a Git repository.").into());
                    }
                    Err(_) => {}
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn open_repo(&mut self, root: PathBuf, cx: &mut Context<Self>) {
        self.head = Head::default();
        self.tree = BranchTree::new(&Refs::default());
        self.repo = Some(root);
        self.repo_error = None;
        self.diff = None;
        self.compare = None;
        self.compare_refs = None;
        self.view = View::Log;
        self.scope_key = ALL_KEY.into();
        self.branch_sel.set_focus(ALL_KEY.into());
        self.refresh_branch_rows(cx);
        self.load_log(LogScope::All, cx);
        self.load_meta(cx);
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.repo.is_none() {
            return;
        }
        self.load_log(scope_for(&self.scope_key), cx);
        self.load_meta(cx);
        if let (Some(compare), Some(_)) = (self.compare.clone(), &self.compare_refs) {
            compare.update(cx, |view, cx| view.refresh(cx));
        }
    }

    fn load_meta(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.repo.clone() else {
            return;
        };
        self.meta_gen += 1;
        self.meta_loading = true;
        let generation = self.meta_gen;
        let task = cx.background_spawn(async move { read_meta(&root) });
        cx.spawn(async move |this, cx| {
            let meta = task.await;
            let _ = this.update(cx, |shell, cx| {
                if shell.meta_gen == generation {
                    shell.apply_meta(meta, cx);
                }
            });
        })
        .detach();
    }

    fn apply_meta(&mut self, meta: Meta, cx: &mut Context<Self>) {
        self.meta_loading = false;
        self.head = meta.head;
        self.log.set_head(self.head.hash.clone());
        let r = &meta.refs;
        let scope_gone = self.scope_key != ALL_KEY
            && !r
                .locals
                .iter()
                .chain(&r.remotes)
                .chain(&r.tags)
                .any(|x| x.full == self.scope_key);
        self.tree = BranchTree::new(r);
        self.refresh_branch_rows(cx);
        if scope_gone {
            self.scope_key = ALL_KEY.into();
            self.branch_sel.set_focus(ALL_KEY.into());
            self.load_log(LogScope::All, cx);
        }
        cx.notify();
    }
}
