mod hearing;

use std::collections::{BTreeMap, BTreeSet};

use crate::desk::windows::Window;
use crate::desk::{Desk, Note, WindowName};
use crate::guard::Guard;
use crate::link::beside::terminal::TerminalPanel;
use crate::terminal::Terminal;
use crate::thread::ThreadId;

struct Running {
    run: u32,
    terminal: Terminal,
}

#[derive(Default)]
pub struct Terminals {
    running: BTreeMap<ThreadId, Running>,
    open: BTreeSet<ThreadId>,
    watched: BTreeMap<WindowName, ThreadId>,
    left: Vec<Guard>,
    runs: u32,
    height: Option<u32>,
    problem: Option<String>,
}

pub struct Watch {
    pub thread: ThreadId,
    pub cols: u16,
    pub rows: u16,
}

impl Desk {
    fn open_terminal(&mut self, thread: ThreadId) {
        let started = self.ensure_terminal(thread);
        self.terminals.problem = match started {
            Ok(()) => {
                self.terminals.open.insert(thread);
                None
            }
            Err(error) => Some(format!("Could not start the terminal: {error}")),
        };
    }

    fn ensure_terminal(&mut self, thread: ThreadId) -> std::io::Result<()> {
        let Some(record) = self.store.thread(thread) else {
            return Ok(());
        };
        if self.terminals.running.contains_key(&thread) {
            return Ok(());
        }
        self.terminals.left.retain_mut(|guard| !guard.is_over());
        self.terminals.runs += 1;
        let (run, inbox) = (self.terminals.runs, self.inbox.clone());
        let tell = move |told| {
            let _ = inbox.send(Note::Terminal { thread, run, told });
        };
        let terminal = Terminal::spawn(&record.folder, Box::new(tell))?;
        let running = Running { run, terminal };
        self.terminals.running.insert(thread, running);
        Ok(())
    }

    pub(in crate::desk) fn end_terminal(&mut self, thread: ThreadId) {
        self.terminals.open.remove(&thread);
        self.terminals.running.remove(&thread);
    }

    pub(in crate::desk) fn end_terminals(&mut self) {
        self.terminals.open.clear();
        self.terminals.running.clear();
        self.terminals.left.clear();
    }

    pub(in crate::desk) fn has_terminal(&self, thread: ThreadId) -> bool {
        self.terminals.running.contains_key(&thread)
    }

    pub(in crate::desk) fn terminal_problem(&self) -> Option<String> {
        self.terminals.problem.clone()
    }

    pub(in crate::desk) fn hide_terminal_problem(&mut self) {
        self.terminals.problem = None;
    }

    pub(in crate::desk) fn panel_of(&self, window: &Window) -> Option<TerminalPanel> {
        let thread = window.thread()?;
        let running = self.terminals.running.get(&thread)?;
        let panel = TerminalPanel {
            thread: thread.0,
            run: running.run,
        };
        self.terminals.open.contains(&thread).then_some(panel)
    }

    pub(in crate::desk) fn terminal_height(&self) -> Option<u32> {
        self.terminals.height
    }

    pub(in crate::desk) fn set_terminal_height(&mut self, height: u32) {
        self.terminals.height = Some(height);
    }
}
