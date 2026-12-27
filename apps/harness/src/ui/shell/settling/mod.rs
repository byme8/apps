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
        let is_draft = self.store.thread(thread).is_none_or(|r| !r.started);
        if is_draft || self.is_active(thread, cx) {
            return;
        }
        let below = self.store.saved().listed_below(thread);
        let mut resting = below.clone();
        resting.retain(|id| !self.is_active(*id, cx));
        if resting.is_empty() {
            self.settle(&[thread], window, cx);
            return;
        }
        let Some(named) = self.named(thread) else {
            return;
        };
        let told = below.iter().filter_map(|id| {
            Some(Below {
                thread: self.named(*id)?,
                working: !resting.contains(id),
                unsent: false,
                settled: false,
            })
        });
        let asked = Asked::SettleTree {
            thread: named,
            below: told.collect(),
        };
        let purpose = Purpose::SettleTree {
            thread,
            below: resting,
        };
        self.ask(purpose, asked, window, cx);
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
        let threads = threads.iter().copied();
        let resting: Vec<ThreadId> = threads.filter(|id| !self.is_active(*id, cx)).collect();
        self.regroup(cx, |saved| {
            let settled = saved.settle(&resting);
            let is_settled = |id: ThreadId| settled.contains(&id);
            for record in saved.threads.iter_mut().filter(|r| is_settled(r.id)) {
                record.unseen = false;
            }
        });
        self.leave_threads(&resting, window, cx);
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
