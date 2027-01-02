use super::StartAt;
use crate::desk::windows::Next;
use crate::desk::{Desk, WindowName};
use crate::instance::{Asked, Reply, Wants};

impl Desk {
    pub(in crate::desk) fn started(&mut self, asked: Asked) {
        if !asked.is_awaited() || self.leaving.is_some() || self.is_about_to_quit() {
            return;
        }
        if !self.store.is_listed() {
            self.asked.push(asked);
            return;
        }
        let main = WindowName::Main;
        match &asked.wants {
            Wants::Threads => asked.answer(Reply::Threads(self.threads_for_app())),
            Wants::Message { thread, text } => {
                let reply = self.message_from_app(*thread, text);
                asked.answer(reply);
            }
            Wants::Window { folder: Some(_) } => self.flush(main, Next::Start(asked)),
            Wants::Window { folder: None } | Wants::Front => self.start_for(main, &asked),
        }
    }

    pub(in crate::desk) fn start_for(&mut self, name: WindowName, asked: &Asked) {
        if !asked.is_awaited() {
            return;
        }
        if let Wants::Window {
            folder: Some(folder),
        } = &asked.wants
        {
            self.start_at(name, &StartAt::in_folder(folder.clone()));
        }
        self.host.come_forward(name);
        asked.done();
    }
}
