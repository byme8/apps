use gpui::{AppContext, Context, ListState, ScrollHandle, Task};

use crate::git::commit::{self, CommitDetails};

use super::load::Slot;
use super::view::{CompareView, Focus, list_state};

pub(super) struct Inspect {
    pub hash: String,
    pub details: Slot<CommitDetails>,
    pub files: ListState,
    pub selected: Option<usize>,
    pub message: ScrollHandle,
    _task: Option<Task<()>>,
}

impl CompareView {
    pub(super) fn commit_hashes(&self, list: Focus) -> Vec<&str> {
        let rows = match list {
            Focus::A => &self.a_rows,
            Focus::B => &self.b_rows,
            Focus::Found => {
                let found = self.search.results.ready().map_or(&[][..], Vec::as_slice);
                return found.iter().map(|c| c.hash.as_str()).collect();
            }
            Focus::Files | Focus::CommitFiles => return Vec::new(),
        };
        rows.iter().map(|r| r.commit.hash.as_str()).collect()
    }

    pub(super) fn inspected(&self) -> Option<&str> {
        self.inspect.as_ref().map(|i| i.hash.as_str())
    }

    pub(super) fn inspect_commit(&mut self, list: Focus, index: usize, cx: &mut Context<Self>) {
        let Some(hash) = self.commit_hashes(list).get(index).map(|h| h.to_string()) else {
            return;
        };
        self.focus = list;
        if self.inspected() == Some(hash.as_str()) {
            cx.notify();
            return;
        }
        self.inspect = Some(Inspect {
            hash,
            details: Slot::Loading,
            files: list_state(),
            selected: None,
            message: ScrollHandle::new(),
            _task: None,
        });
        self.diff.update(cx, |d, cx| d.clear(cx));
        self.reload_inspect(cx);
    }

    pub(super) fn reload_inspect(&mut self, cx: &mut Context<Self>) {
        let Some(hash) = self.inspected().map(str::to_string) else {
            return;
        };
        let repo = self.repo.clone();
        let wanted = hash.clone();
        let task = cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_spawn(async move { commit::details(&repo, &wanted) })
                .await;
            let _ = this.update(cx, |this, cx| {
                let Some(inspect) = this.inspect.as_mut().filter(|i| i.hash == hash) else {
                    return;
                };
                let count = loaded.as_ref().map_or(0, |d| d.files.len());
                inspect.details = loaded.map_or_else(|e| Slot::Failed(e.message), Slot::Ready);
                inspect.files.reset(count);
                inspect.selected = inspect
                    .selected
                    .filter(|&i| i < count)
                    .or((count > 0).then_some(0));
                this.show_inspected_file(cx);
                cx.notify();
            });
        });
        if let Some(inspect) = self.inspect.as_mut() {
            inspect._task = Some(task);
        }
        cx.notify();
    }

    pub(super) fn close_inspect(&mut self, cx: &mut Context<Self>) {
        self.inspect = None;
        self.focus = Focus::Files;
        self.diff.update(cx, |d, cx| d.clear(cx));
        self.refresh_selection(cx);
        cx.notify();
    }

    pub(super) fn select_commit_file(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(inspect) = self.inspect.as_mut() else {
            return;
        };
        inspect.selected = Some(index);
        inspect.files.scroll_to_reveal_item(index);
        self.focus = Focus::CommitFiles;
        self.show_inspected_file(cx);
        cx.notify();
    }

    pub(super) fn show_inspected_file(&mut self, cx: &mut Context<Self>) {
        let Some(inspect) = &self.inspect else { return };
        let (Some(d), Some(i)) = (inspect.details.ready(), inspect.selected) else {
            return;
        };
        let Some(f) = d.files.get(i) else { return };
        let parent = d.parents.first().cloned().filter(|_| f.status != 'A');
        let (hash, path, old_path) = (d.hash.clone(), f.path.clone(), f.old_path.clone());
        self.diff
            .update(cx, |pane, cx| pane.show(parent, hash, path, old_path, cx));
    }
}
