use std::collections::HashMap;

use super::command::Command;
use super::small::SmallPurpose;
use crate::thread::ThreadId;

#[derive(Default)]
pub struct Openings {
    since: HashMap<ThreadId, u64>,
    closing: HashMap<ThreadId, u64>,
}

impl Openings {
    pub fn sent(&mut self, id: u64, command: &Command) {
        match command {
            Command::Create { thread, .. } | Command::Resume { thread, .. } => {
                self.since.insert(*thread, id);
            }
            Command::Close { thread } => {
                self.since.insert(*thread, id);
                self.closing.insert(*thread, id);
            }
            _ => {}
        }
    }

    pub fn answered(&mut self, id: u64, command: &Command) {
        if let Command::Close { thread } = command
            && self.closing.get(thread) == Some(&id)
        {
            self.closing.remove(thread);
        }
    }

    pub fn is_stale(&self, id: u64, command: &Command) -> bool {
        let is_sorting = matches!(
            command,
            Command::AskSmall {
                purpose: SmallPurpose::Sorting,
                ..
            }
        );
        if is_sorting {
            return false;
        }
        let since = command.thread().and_then(|thread| self.since.get(&thread));
        since.is_some_and(|since| id < *since)
    }

    pub fn is_closing(&self, thread: ThreadId) -> bool {
        self.closing.contains_key(&thread)
    }
}
