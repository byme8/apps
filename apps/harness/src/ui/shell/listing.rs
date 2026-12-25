use std::collections::HashMap;

use gpui::Context;

use super::Shell;
use crate::store::record::Record;
use crate::thread::state::State;
use crate::thread::{Thread, ThreadId};
use crate::ui::close_dialog::Named;
use crate::ui::sidebar::model::{self, GroupName, Mark, folder_name, title_of};
use crate::ui::tabs::view::Face;

fn mark_of(thread: &Thread) -> Mark {
    match thread.state() {
        State::Working => Mark::Working,
        State::Waiting if thread.permissions().is_empty() => Mark::Asking,
        State::Waiting => Mark::Waiting,
        State::Failed(_) => Mark::Failed,
        State::Closed | State::Loading | State::Idle if thread.is_held() => Mark::Working,
        State::Closed | State::Loading | State::Idle => Mark::None,
    }
}

fn face_of(record: &Record) -> Face {
    let title = title_of(record);
    let folder = record.folder.display();
    Face {
        tooltip: format!("{title} — {folder}").into(),
        detail: Some(folder_name(&record.folder)),
        title,
    }
}

impl Shell {
    pub(super) fn named(&self, thread: ThreadId) -> Option<Named> {
        let record = self.store.thread(thread)?;
        Some(Named {
            title: title_of(record),
            folder: folder_name(&record.folder),
        })
    }

    pub(super) fn refresh(&self, cx: &mut Context<Self>) {
        self.quit_requests.hold(!self.busy(cx).is_empty());
        if !self.store.is_listed() {
            cx.notify();
            return;
        }
        let marks: HashMap<ThreadId, Mark> = self
            .panes
            .iter()
            .map(|(thread, pane)| (*thread, mark_of(pane.read(cx).thread())))
            .collect();
        let mark = |thread: ThreadId| marks.get(&thread).copied().unwrap_or(Mark::None);
        let saved = self.store.saved();
        let sections = model::sections(saved, &self.harnesses, &mark);
        let folders = model::folder_choices(saved);
        let groups: Vec<GroupName> = saved
            .groups
            .iter()
            .map(|group| GroupName {
                id: group.id,
                name: group.name.clone().into(),
            })
            .collect();
        let tabs = self.bar.read(cx).tabs();
        let faces: HashMap<ThreadId, Face> = tabs
            .list()
            .iter()
            .filter_map(|tab| Some((tab.thread, face_of(self.store.thread(tab.thread)?))))
            .collect();
        let active = self.active;
        self.sidebar.update(cx, |sidebar, cx| {
            sidebar.show(sections, folders, groups, active, cx);
        });
        self.bar.update(cx, |bar, cx| bar.show(faces, cx));
        self.show_details(cx);
        cx.notify();
    }

    #[cfg(test)]
    pub fn details_usage(&self, cx: &gpui::App) -> Option<crate::server::event::Usage> {
        self.details.read(cx).usage()
    }

    fn show_details(&self, cx: &mut Context<Self>) {
        let Some(record) = self.active.and_then(|thread| self.store.thread(thread)) else {
            return;
        };
        let folder = record.folder.clone();
        let pane = self.active_pane();
        let usage = pane.and_then(|pane| pane.read(cx).thread().usage());
        let is_open = self.details_over || !self.store.saved().hides_details;
        self.details.update(cx, |details, cx| {
            details.show(folder, usage, is_open, cx);
        });
    }
}
