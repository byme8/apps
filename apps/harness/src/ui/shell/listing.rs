use std::collections::HashMap;
use std::sync::Arc;

use gpui::{App, Context, SharedString};

use super::Shell;
use crate::harness::names::Names;
use crate::store::record::Record;
use crate::thread::state::State;
use crate::thread::{Thread, ThreadId};
use crate::ui::close_dialog::Named;
use crate::ui::details::{OfGroup, Shown, StartedBy};
use crate::ui::pane::Pane;
use crate::ui::sidebar::model::{self, GroupName, Mark, Section, folder_name, title_of};
use crate::ui::sidebar::settled::settled_section;

fn mark_of(pane: &Pane) -> Mark {
    let thread = pane.thread();
    if matches!(thread.state(), State::Failed(_)) {
        Mark::Failed
    } else if !thread.permissions().is_empty() {
        Mark::Waiting
    } else if !thread.questions().is_empty() {
        Mark::Asking
    } else if thread.is_busy() {
        Mark::Working
    } else if holds_message(pane) {
        Mark::Held
    } else {
        Mark::None
    }
}

fn holds_message(pane: &Pane) -> bool {
    let queue = pane.thread().queue();
    queue.is_held() || pane.is_reading() && queue.messages().next().is_some()
}

impl Shell {
    pub(super) fn named(&self, thread: ThreadId) -> Option<Named> {
        let record = self.store.thread(thread)?;
        Some(Named {
            title: title_of(record),
            folder: folder_name(&record.folder),
        })
    }

    pub(super) fn is_active(&self, thread: ThreadId, cx: &App) -> bool {
        let pane = self.panes.get(&thread);
        pane.is_some_and(|pane| mark_of(pane.read(cx)).is_active())
    }

    pub(super) fn marks(&self, cx: &App) -> HashMap<ThreadId, Mark> {
        let has_message_waiting = |record: &&Record| {
            !self.panes.contains_key(&record.id) && !record.unsent.queue.is_empty()
        };
        let threads = self.store.saved().threads.iter();
        let unopened = threads.filter(has_message_waiting);
        self.panes
            .iter()
            .map(|(thread, pane)| (*thread, mark_of(pane.read(cx))))
            .chain(unopened.map(|record| (record.id, Mark::Held)))
            .collect()
    }

    pub(super) fn tell_names(&self, cx: &mut Context<Self>) {
        let threads = self.store.saved().threads.iter();
        let started = threads.filter(|record| record.started);
        let named = started.map(|record| (record.id, title_of(record).to_string()));
        let names = Names::new(&self.harnesses, named);
        if **self.names.borrow() == names {
            return;
        }
        let names = Arc::new(names);
        self.names.replace(names.clone());
        for pane in self.panes.values() {
            pane.update(cx, |pane, cx| pane.know(names.clone(), cx));
        }
    }

    fn unlisted(&self, shown: &[&[Section]], mark: &dyn Fn(ThreadId) -> Mark) -> Vec<Section> {
        let saved = self.store.saved();
        let mut rows = shown.iter().copied().flatten().flat_map(|s| &s.rows);
        let is_shown = self
            .active
            .is_none_or(|open| rows.any(|row| row.id == open));
        if is_shown || saved.filtered_folders().is_empty() {
            return Vec::new();
        }
        model::sections_in(saved, &[], &self.harnesses, mark)
    }

    pub(super) fn refresh(&self, cx: &mut Context<Self>) {
        self.hold_quitting(cx);
        if !self.store.is_listed() {
            cx.notify();
            return;
        }
        self.tell_names(cx);
        let saved = self.store.saved();
        for (thread, pane) in &self.panes {
            let group = saved.group_of(*thread);
            pane.update(cx, |pane, _| pane.heed_notes(group));
        }
        self.tell_notes_editor(cx);
        let marks = self.marks(cx);
        let mark = |thread: ThreadId| marks.get(&thread).copied().unwrap_or(Mark::None);
        let sections = model::sections(saved, &self.harnesses, &mark);
        let settled = settled_section(saved, &self.harnesses, &mark);
        let unlisted = self.unlisted(&[&sections, &settled], &mark);
        let folders = model::folder_choices(saved);
        let groups: Vec<GroupName> = saved
            .groups
            .iter()
            .map(|group| GroupName {
                id: group.id,
                name: group.name.clone().into(),
                has_notes: !group.notes.is_empty(),
            })
            .collect();
        let active = self.active;
        self.sidebar.update(cx, |sidebar, cx| {
            sidebar.keep_unlisted(unlisted);
            sidebar.show(sections, settled, folders, groups, active, cx);
        });
        self.show_details(cx);
        self.show_place(cx);
        cx.notify();
    }

    fn show_place(&self, cx: &mut Context<Self>) {
        let Some((record, pane)) = self.active.and_then(|thread| {
            let draft = self.store.thread(thread).filter(|record| !record.started);
            draft.zip(self.panes.get(&thread))
        }) else {
            return;
        };
        let parent = record.parent.and_then(|parent| self.store.thread(parent));
        let under = parent.map(|parent| format!("Under \u{201C}{}\u{201D}", title_of(parent)));
        let group = record.group.and_then(|id| self.store.saved().group(id));
        let inside = group.map(|group| format!("In \u{201C}{}\u{201D}", group.name));
        let place = under.or(inside).map(SharedString::from);
        pane.update(cx, |pane, cx| pane.show_place(place, cx));
    }

    #[cfg(test)]
    pub fn details_usage(&self, cx: &gpui::App) -> Option<crate::server::event::Usage> {
        self.details.read(cx).usage()
    }

    fn show_details(&self, cx: &mut Context<Self>) {
        let Some(record) = self.active.and_then(|thread| self.store.thread(thread)) else {
            return;
        };
        let started_by = record.creator.as_ref().map(|creator| {
            let present = self.store.thread(creator.thread);
            StartedBy {
                title: present.map_or_else(|| creator.title.clone().into(), title_of),
                thread: present.map(|record| record.id),
            }
        });
        let group = self.store.saved().group_of(record.id);
        let thread = self.active_pane().map(|pane| pane.read(cx).thread());
        let shown = Shown {
            folder: record.folder.clone(),
            usage: thread.and_then(Thread::usage),
            started_by,
            is_settled: record.is_settled(),
            group: group.map(|group| OfGroup {
                id: group.id,
                name: group.name.clone().into(),
                has_notes: !group.notes.is_empty(),
            }),
            sub_agents: thread.map_or_else(Arc::default, |thread| thread.sub_agents().clone()),
            open_sub_agent: thread
                .and_then(Thread::opened_sub_agent)
                .map(|run| run.about.id.clone()),
        };
        let is_open = self.details_over || !self.store.saved().hides_details;
        self.details
            .update(cx, |details, cx| details.show(shown, is_open, cx));
    }
}
