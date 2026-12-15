use gpui::{AppContext, Context};

use super::diff_load::Source;
use super::diff_pane::{FileDiffPane, PaneState};
use super::diff_save;
use super::diff_title::Title;

impl FileDiffPane {
    pub(super) fn note(&mut self, title: Title, note: String, cx: &mut Context<Self>) {
        self.generation += 1;
        self.title = Some(title);
        self.release_images(cx);
        self.state = PaneState::Note(note.into());
        self._task = None;
        self.lsp_sync(cx);
        cx.notify();
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.generation += 1;
        self.state = PaneState::Idle;
        self.title = None;
        self.shown_sources = None;
        self.release_images(cx);
        self._task = None;
        self.lsp_sync(cx);
        cx.notify();
    }

    pub fn reload(&mut self, cx: &mut Context<Self>) {
        if let Some(p) = self.shown_sources.clone() {
            self.load(p.old, p.new, p.title, cx);
        }
    }

    pub(super) fn shows_text_of(&self, old: &Source, new: &Source) -> bool {
        matches!(self.state, PaneState::Ready)
            && self.image.is_none()
            && self
                .shown_sources
                .as_ref()
                .is_some_and(|p| p.old == *old && p.new == *new)
    }

    pub(super) fn check_disk(&mut self, cx: &mut Context<Self>) {
        let Some(Source::Work(path)) = self.shown_sources.as_ref().map(|p| p.new.clone()) else {
            return;
        };
        let Some(known) = self.disk.map(|d| d.hash) else {
            return;
        };
        let file = self.repo.join(path);
        cx.spawn(async move |this, cx| {
            let now = cx
                .background_spawn(
                    async move { std::fs::read(&file).ok().map(|b| diff_save::hash(&b)) },
                )
                .await;
            let _ = this.update(cx, |this, cx| {
                let changed = now.filter(|&h| h != known);
                if this.disk_changed != changed && this.view.read(cx).is_dirty() {
                    this.disk_changed = changed;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn take_disk(&mut self, cx: &mut Context<Self>) {
        let Some(hash) = self.disk_changed.take() else {
            return;
        };
        if let Some(disk) = self.disk.as_mut() {
            disk.hash = hash;
        }
        cx.notify();
    }

    pub(super) fn reload_disk(&mut self, cx: &mut Context<Self>) {
        self.disk_changed = None;
        self.shown_stamp = None;
        self.save_note = None;
        self.view.update(cx, |v, cx| v.set_editable(false, cx));
        self.reload(cx);
    }
}
