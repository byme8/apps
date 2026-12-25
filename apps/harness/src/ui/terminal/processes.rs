use std::collections::HashMap;
use std::io::{Error, ErrorKind, Result};
use std::path::Path;

use gpui::{Context, Entity, EventEmitter, Subscription};
use ui_kit_terminal::{Terminal, TerminalEvent, TerminalOptions};

use crate::thread::ThreadId;

pub struct Exited(pub ThreadId);

struct Running {
    terminal: Entity<Terminal>,
    _exit: Subscription,
}

#[derive(Default)]
pub struct Terminals {
    running: HashMap<ThreadId, Running>,
}

impl EventEmitter<Exited> for Terminals {}

impl Terminals {
    pub fn of(&self, thread: ThreadId) -> Option<&Entity<Terminal>> {
        self.running.get(&thread).map(|running| &running.terminal)
    }

    pub fn ensure(
        &mut self,
        thread: ThreadId,
        folder: &Path,
        cx: &mut Context<Self>,
    ) -> Result<Entity<Terminal>> {
        if let Some(terminal) = self.of(thread) {
            return Ok(terminal.clone());
        }
        if !folder.is_dir() {
            let missing = format!("the folder {} is missing", folder.display());
            return Err(Error::new(ErrorKind::NotFound, missing));
        }
        let options = TerminalOptions {
            cwd: Some(folder.to_path_buf()),
            ..TerminalOptions::default()
        };
        let terminal = Terminal::spawn(&options, cx)?;
        let exit = cx.subscribe(&terminal, move |terminals, _, event, cx| {
            if *event == TerminalEvent::Exited {
                terminals.end(thread);
                cx.emit(Exited(thread));
            }
        });
        let running = Running {
            terminal: terminal.clone(),
            _exit: exit,
        };
        self.running.insert(thread, running);
        Ok(terminal)
    }

    pub fn end(&mut self, thread: ThreadId) {
        self.running.remove(&thread);
    }

    pub fn end_all(&mut self) {
        self.running.clear();
    }
}
