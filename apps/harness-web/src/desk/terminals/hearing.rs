use super::Watch;
use crate::desk::windows::Next;
use crate::desk::{Desk, WindowName};
use crate::link::beside::terminal::TerminalAct;
use crate::terminal::{Order, SendBytes, Told};
use crate::thread::ThreadId;

fn typed(text: String, is_binary: bool) -> Vec<u8> {
    if is_binary {
        text.chars().map(|letter| letter as u8).collect()
    } else {
        text.into_bytes()
    }
}

impl Desk {
    fn order(&self, thread: ThreadId, order: Order) {
        if let Some(running) = self.terminals.running.get(&thread) {
            running.terminal.order(order);
        }
    }

    pub(in crate::desk) fn intend_terminal(
        &mut self,
        _: WindowName,
        thread: ThreadId,
        act: TerminalAct,
    ) {
        match act {
            TerminalAct::Open => self.open_terminal(thread),
            TerminalAct::Hide => {
                self.terminals.open.remove(&thread);
            }
            TerminalAct::Type { text, is_binary } => {
                self.order(thread, Order::Input(typed(text, is_binary)));
            }
            TerminalAct::Size { cols, rows } => self.order(thread, Order::Size { cols, rows }),
            TerminalAct::Taken { view, bytes } => {
                let bytes = bytes as usize;
                self.order(thread, Order::Taken { view, bytes });
            }
        }
    }

    pub(in crate::desk) fn watch_terminal(
        &mut self,
        window: WindowName,
        Watch { thread, cols, rows }: Watch,
        send: SendBytes,
    ) {
        if self.open_in(window) != Some(thread) || !self.terminals.open.contains(&thread) {
            return;
        }
        self.unwatch_terminals(window);
        self.terminals.watched.insert(window, thread);
        self.order(thread, Order::Watch { cols, rows, send });
    }

    pub(in crate::desk) fn unwatch_terminals(&mut self, window: WindowName) {
        if let Some(thread) = self.terminals.watched.remove(&window) {
            self.order(thread, Order::Unwatch);
        }
    }

    pub(in crate::desk) fn watched_terminal(&self, window: WindowName) -> Option<ThreadId> {
        self.terminals.watched.get(&window).copied()
    }

    pub(in crate::desk) fn unwatch_left(&mut self, window: WindowName) {
        if self.watched_terminal(window) != self.open_in(window) {
            self.unwatch_terminals(window);
        }
    }

    pub(in crate::desk) fn terminal_told(&mut self, (thread, run): (ThreadId, u32), told: Told) {
        match told {
            Told::Copy(text) => self.host.copy(text),
            Told::Ended => self.terminal_ended(thread, run),
        }
    }

    fn terminal_ended(&mut self, thread: ThreadId, run: u32) {
        let running = self.terminals.running.get(&thread);
        if running.is_none_or(|running| running.run != run) {
            return;
        }
        self.terminals.open.remove(&thread);
        if let Some(mut ended) = self.terminals.running.remove(&thread) {
            self.terminals.left.extend(ended.terminal.take_guard());
        }
        let blank = self.blank_drafts();
        if !blank.is_empty() {
            self.flush(WindowName::Main, Next::Sweep(blank));
        }
    }
}
