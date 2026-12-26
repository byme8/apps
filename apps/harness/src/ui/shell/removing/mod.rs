use gpui::{App, Context, Window};

use super::Shell;
use super::dialogs::Purpose;
use crate::thread::ThreadId;
use crate::ui::close_dialog::{Asked, Below};

impl Shell {
    pub(super) fn is_working(&self, thread: ThreadId, cx: &App) -> bool {
        let pane = self.panes.get(&thread);
        pane.is_some_and(|pane| pane.read(cx).thread().is_busy())
    }

    pub(super) fn ask_to_remove(
        &mut self,
        thread: ThreadId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(named) = self.named(thread) else {
            return;
        };
        let working = self.is_working(thread, cx);
        let unsent = self.holds_text(thread, cx);
        if self.store.thread(thread).is_some_and(|r| !r.started) && unsent {
            let purpose = Purpose::DiscardDraft(thread);
            return self.ask(purpose, Asked::DiscardDraft, window, cx);
        }
        let below = self.store.saved().below(thread);
        if !below.is_empty() {
            let told = below.iter().filter_map(|id| {
                Some(Below {
                    thread: self.named(*id)?,
                    working: self.is_working(*id, cx),
                    unsent: self.holds_text(*id, cx),
                    settled: self.store.thread(*id).is_some_and(|r| r.is_settled()),
                })
            });
            let asked = Asked::RemoveTree {
                thread: named,
                working,
                unsent,
                below: told.collect(),
            };
            self.ask(Purpose::RemoveTree { thread, below }, asked, window, cx);
            return;
        }
        if !working && !unsent {
            self.remove(&[thread], window, cx);
            return;
        }
        let asked = Asked::Remove {
            thread: named,
            working,
            unsent,
        };
        self.ask(Purpose::Remove(thread), asked, window, cx);
    }

    pub(super) fn remove_tree(
        &mut self,
        thread: ThreadId,
        asked: &[ThreadId],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut removed = self.store.saved().below(thread);
        removed.retain(|below| asked.contains(below));
        removed.insert(0, thread);
        self.remove(&removed, window, cx);
    }

    pub(super) fn remove(
        &mut self,
        threads: &[ThreadId],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        for thread in threads {
            self.save_unsent_of(*thread, cx);
            if let Some(pane) = self.panes.remove(thread) {
                pane.update(cx, |pane, cx| {
                    pane.save(cx);
                    pane.stop(cx);
                    pane.close(cx);
                });
            }
            self.terminal.end(*thread, cx);
            self.unsaved.remove(thread);
        }
        for thread in threads.iter().rev() {
            self.store.remove(cx, *thread);
        }
        self.leave_threads(threads, window, cx);
    }
}
