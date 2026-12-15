use std::rc::Rc;

use gpui::{AppContext, Context};

use super::shell::Shell;
use crate::git::commit::{self, CommitDetails};

pub enum Details {
    None,
    Loading(String, Option<Rc<CommitDetails>>),
    Ready(Rc<CommitDetails>),
    Failed(String),
}

impl Details {
    fn is_for(&self, hash: &str) -> bool {
        match self {
            Details::Loading(h, _) => h == hash,
            Details::Ready(d) => d.hash == hash,
            _ => false,
        }
    }

    pub fn ready(&self) -> Option<&Rc<CommitDetails>> {
        match self {
            Details::Ready(d) => Some(d),
            _ => None,
        }
    }
}

impl Shell {
    pub fn load_details(&mut self, hash: String, cx: &mut Context<Self>) {
        if self.details.is_for(&hash) {
            return;
        }
        let Some(repo) = self.repo.clone() else {
            return;
        };
        let old = match &self.details {
            Details::Ready(d) | Details::Loading(_, Some(d)) => Some(d.clone()),
            _ => None,
        };
        if old.is_none() {
            self.file_sel = None;
            self.files_list.reset(0);
            self.chrome.files_glide = Default::default();
        }
        self.details = Details::Loading(hash.clone(), old);
        let rev = hash.clone();
        let task = cx.background_spawn(async move { commit::details(&repo, &rev) });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |shell, cx| {
                if !matches!(&shell.details, Details::Loading(h, _) if *h == hash) {
                    return;
                }
                shell.details = match result {
                    Ok(d) => Details::Ready(Rc::new(d)),
                    Err(e) => Details::Failed(e.message),
                };
                let count = shell.details.ready().map_or(0, |d| d.files.len());
                shell.files_list.reset(count);
                shell.chrome.files_glide = Default::default();
                shell.uniform(&shell.files_list.clone());
                shell
                    .message_scroll
                    .set_offset(gpui::point(gpui::px(0.), gpui::px(0.)));
                if count > 0 {
                    shell.select_file(0, cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn select_file(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some(d) = self.details.ready() else {
            return;
        };
        if i >= d.files.len() {
            return;
        }
        self.file_sel = Some(i);
        self.files_list.scroll_to_reveal_item(i);
        self.show_selected_file(cx);
        cx.notify();
    }

    pub fn show_selected_file(&mut self, cx: &mut Context<Self>) {
        let (Some(d), Some(i), Some(diff)) =
            (self.details.ready(), self.file_sel, self.diff.clone())
        else {
            return;
        };
        let Some(f) = d.files.get(i) else { return };
        let old = d.parents.first().cloned();
        let (new, path, old_path) = (d.hash.clone(), f.path.clone(), f.old_path.clone());
        diff.update(cx, |pane, cx| pane.show(old, new, path, old_path, cx));
    }
}
