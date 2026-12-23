mod list;

use std::time::Duration;

use gpui::{App, Context};

use super::Shell;
use crate::thread::ThreadId;
use crate::thread::message::ImageFile;

const HOLD: Duration = Duration::from_millis(400);
pub(super) const UNSAID: Duration = Duration::from_secs(1);

impl Shell {
    pub(super) fn unsent_changed(&mut self, thread: ThreadId, cx: &mut Context<Self>) {
        self.unsaved.insert(thread);
        if self.saving.is_some() {
            return;
        }
        self.saving = Some(cx.spawn(async move |shell, cx| {
            cx.background_executor().timer(HOLD).await;
            let _ = shell.update(cx, |shell, cx| {
                shell.save_unsent(cx);
                shell.refresh(cx);
            });
        }));
    }

    fn save_unsent(&mut self, cx: &mut App) {
        self.saving = None;
        for thread in std::mem::take(&mut self.unsaved) {
            self.save_unsent_of(thread, cx);
        }
    }

    pub(super) fn save_unsent_of(&mut self, thread: ThreadId, cx: &mut App) {
        let Some(pane) = self.panes.get(&thread) else {
            return;
        };
        let unsent = pane.read(cx).unsent(cx);
        let record = self.store.thread(thread);
        if record.is_none_or(|record| record.unsent == unsent) {
            return;
        }
        self.store.edit(cx, thread, |record| record.unsent = unsent);
    }

    pub(super) fn images_done(&mut self, thread: ThreadId, images: &[ImageFile], cx: &mut App) {
        self.save_unsent_of(thread, cx);
        self.save_conversation(thread, cx);
        self.store.discard_images(images);
    }

    pub(super) fn save_conversation(&self, thread: ThreadId, cx: &mut App) {
        if let Some(pane) = self.panes.get(&thread) {
            pane.update(cx, |pane, cx| pane.save(cx));
        }
    }

    pub(in crate::ui) fn discard_unshown(&mut self, images: &[ImageFile]) {
        self.store.discard_images(images);
    }

    pub(super) fn save_and_end(&mut self, cx: &mut App) {
        self.unsaved.extend(self.panes.keys().copied());
        self.save_unsent(cx);
        for pane in self.panes.values() {
            pane.update(cx, |pane, cx| pane.save(cx));
        }
        self.store.end();
    }

    pub(super) fn follow_troubles(&self, cx: &mut Context<Self>) {
        let troubles = self.store.troubles();
        cx.spawn(async move |shell, cx| {
            while troubles.recv_async().await.is_ok() {
                let shown = shell.update(cx, |shell, cx| {
                    shell.show_doing_soon(cx);
                    cx.notify();
                });
                if shown.is_err() {
                    return;
                }
            }
        })
        .detach();
    }

    fn show_doing_soon(&self, cx: &mut Context<Self>) {
        let Some((_, elapsed)) = self.store.doing() else {
            return;
        };
        let left = UNSAID.saturating_sub(elapsed);
        cx.spawn(async move |shell, cx| {
            cx.background_executor().timer(left).await;
            let _ = shell.update(cx, |_, cx| cx.notify());
        })
        .detach();
    }

    pub(super) fn holds_text(&self, thread: ThreadId, cx: &App) -> bool {
        match self.panes.get(&thread) {
            Some(pane) => !pane.read(cx).unsent(cx).is_empty(),
            None => self
                .store
                .thread(thread)
                .is_some_and(|record| !record.unsent.is_empty()),
        }
    }
}
