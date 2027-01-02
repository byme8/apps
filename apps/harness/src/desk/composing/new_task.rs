use crate::desk::windows::Window;
use crate::desk::{Desk, WindowName};
use crate::link::compose::new_task::NewTask;
use crate::link::shown::cited;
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
        if let Some(window) = self.window_mut(name) {
            window.composing.new_task = Some(main);
        }
        self.tend(main);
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
        let citations = talk.draft.cited.citations().iter();
        Some(NewTask {
            thread: talk.id().0,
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
