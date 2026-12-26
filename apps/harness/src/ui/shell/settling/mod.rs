use gpui::{Context, Window};

use super::Shell;
use super::dialogs::Purpose;
use crate::thread::ThreadId;
use crate::ui::close_dialog::{Asked, Below};

impl Shell {
    pub(super) fn ask_to_settle(
        &mut self,
        thread: ThreadId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.store.thread(thread).is_none_or(|r| !r.started) {
            return;
        }
        let below = self.store.saved().listed_below(thread);
        if below.is_empty() {
            self.settle(&[thread], window, cx);
            return;
        }
        let Some(named) = self.named(thread) else {
            return;
        };
        let told = below.iter().filter_map(|id| {
            Some(Below {
                thread: self.named(*id)?,
                working: self.is_working(*id, cx),
                unsent: false,
                settled: false,
            })
        });
        let asked = Asked::SettleTree {
            thread: named,
            below: told.collect(),
        };
        self.ask(Purpose::SettleTree { thread, below }, asked, window, cx);
    }

    pub(super) fn settle_tree(
        &mut self,
        thread: ThreadId,
        asked: &[ThreadId],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut settled = self.store.saved().listed_below(thread);
        settled.retain(|below| asked.contains(below));
        settled.insert(0, thread);
        self.settle(&settled, window, cx);
    }

    pub(super) fn settle(
        &mut self,
        threads: &[ThreadId],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.regroup(cx, |saved| {
            let settled = saved.settle(threads);
            let is_settled = |id: ThreadId| settled.contains(&id);
            for record in saved.threads.iter_mut().filter(|r| is_settled(r.id)) {
                record.unseen = false;
            }
        });
        self.leave_threads(threads, window, cx);
        self.leave_empty_sidebar(window, cx);
    }

    pub(super) fn bring_back(&mut self, thread: ThreadId, cx: &mut Context<Self>) {
        self.regroup(cx, |saved| {
            let mut threads = saved.below(thread);
            threads.push(thread);
            saved.bring_back(&threads)
        });
    }

    pub(super) fn stirred(&mut self, thread: ThreadId, cx: &mut Context<Self>) {
        let is_settled = self.store.thread(thread).is_some_and(|r| r.is_settled());
        if is_settled && self.leaving.is_none() {
            self.regroup(cx, |saved| saved.bring_back(&[thread]));
        }
    }
}
