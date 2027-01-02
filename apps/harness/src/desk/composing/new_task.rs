use crate::desk::windows::Window;
use crate::desk::{Desk, WindowName};
use crate::link::compose::new_task::NewTask;
use crate::link::shown::cited;
use crate::list::model::title_of;
use crate::thread::ThreadId;

impl Desk {
    pub(in crate::desk) fn show_new_task(&mut self, name: WindowName, is_shown: bool) {
        if !is_shown {
            self.leave_new_task(name);
            return;
        }
        let apparatus = self.store.saved().apparatus;
        let Some(main) = apparatus.main.filter(|_| apparatus.is_on) else {
            return;
        };
        if self.is_asking(name) || self.open_in(name) == Some(main) || !self.open_talk(main) {
            return;
        }
        self.put_box(name, main);
    }

    pub(in crate::desk) fn put_box(&mut self, name: WindowName, thread: ThreadId) {
        if let Some(window) = self.window_mut(name) {
            window.composing.new_task = Some(thread);
        }
        self.tend(thread);
    }

    pub(in crate::desk) fn leave_box(&mut self, thread: ThreadId) {
        for window in &mut self.windows {
            if window.composing.new_task == Some(thread) {
                window.composing.new_task = None;
            }
        }
    }

    pub(in crate::desk) fn leave_new_task(&mut self, name: WindowName) {
        let window = self.window_mut(name);
        let Some(main) = window.and_then(|window| window.composing.new_task.take()) else {
            return;
        };
        self.box_left(name, Some(main));
        self.save_now(main);
        self.tend(main);
        self.drop_closed();
    }

    pub(in crate::desk) fn has_box(&self, thread: ThreadId) -> bool {
        let mut windows = self.windows.iter();
        self.is_open(thread) || windows.any(|window| window.composing.new_task == Some(thread))
    }

    pub(in crate::desk) fn new_task_of(&self, window: &Window) -> Option<NewTask> {
        let talk = self.talks.get(&window.composing.new_task?)?;
        let origin = self.forks.origin(talk.id());
        let origin = origin.and_then(|origin| self.store.thread(origin));
        let citations = talk.draft.cited.citations().iter();
        Some(NewTask {
            thread: talk.id().0,
            fork_of: origin.map(|record| title_of(record).to_string()),
            composed: talk.draft.composed(),
            message_box: talk.message_box(),
            options: talk.options(),
            commands: talk.commands(),
            found_files: talk.found_files(),
            citations: citations
                .map(|drafted| cited::citation(drafted.id, &drafted.citation))
                .collect(),
            problem: talk.why_failed(),
        })
    }
}
