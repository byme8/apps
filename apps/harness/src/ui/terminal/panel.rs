use std::collections::HashSet;

use gpui::{
    AnyElement, App, Axis, Context, Div, Entity, FocusHandle, Focusable, Stateful, Subscription,
    Toggled, Window, div, prelude::*,
};
use ui_kit_gpui::glyph;
use ui_kit_gpui::split::{SplitState, split};
use ui_kit_gpui::widgets::{icon_button, labelled, tip};

use super::processes::{Exited, Terminals};
use super::{TOGGLE_TIP, ToggleTerminal};
use crate::thread::ThreadId;
use crate::ui::shell::Shell;

const BODY_RATIO: f32 = 0.65;
const MIN_BODY: f32 = 160.0;
const MIN_TERMINAL: f32 = 120.0;

pub struct TerminalPanel {
    terminals: Entity<Terminals>,
    open: HashSet<ThreadId>,
    split: SplitState,
    focus: FocusHandle,
    pub(in crate::ui) failure: Option<String>,
    _exits: Subscription,
}

impl TerminalPanel {
    pub fn new(window: &mut Window, cx: &mut Context<Shell>) -> Self {
        let terminals = cx.new(|_| Terminals::default());
        let exits = cx.subscribe_in(&terminals, window, |shell, _, exited, window, cx| {
            let Exited(thread) = *exited;
            shell.terminal_exited(thread, window, cx);
        });
        Self {
            terminals,
            open: HashSet::new(),
            split: SplitState::ratio(Axis::Vertical, BODY_RATIO, MIN_BODY, MIN_TERMINAL),
            focus: cx.focus_handle(),
            failure: None,
            _exits: exits,
        }
    }

    fn is_open(&self, thread: ThreadId) -> bool {
        self.open.contains(&thread)
    }

    pub fn is_running(&self, thread: ThreadId, cx: &App) -> bool {
        self.terminals.read(cx).of(thread).is_some()
    }

    pub fn end(&mut self, thread: ThreadId, cx: &mut App) {
        self.open.remove(&thread);
        self.terminals
            .update(cx, |terminals, _| terminals.end(thread));
    }

    pub fn end_all(&mut self, cx: &mut App) {
        self.open.clear();
        self.terminals
            .update(cx, |terminals, _| terminals.end_all());
    }
}

impl Shell {
    #[cfg(test)]
    pub fn terminal_failure(&self) -> Option<&str> {
        self.terminal.failure.as_deref()
    }

    pub(in crate::ui) fn toggle_terminal(
        &mut self,
        _: &ToggleTerminal,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(thread) = self.active_thread() else {
            return;
        };
        if self.terminal.is_open(thread) && self.terminal.focus.contains_focused(window, cx) {
            self.hide_terminal(thread, window, cx);
        } else {
            self.show_terminal(thread, window, cx);
        }
    }

    fn show_terminal(&mut self, thread: ThreadId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(folder) = self.record(thread).map(|record| record.folder.clone()) else {
            return;
        };
        let started = self
            .terminal
            .terminals
            .update(cx, |terminals, cx| terminals.ensure(thread, &folder, cx));
        self.terminal.failure = match started {
            Ok(terminal) => {
                self.terminal.open.insert(thread);
                window.focus(&terminal.focus_handle(cx), cx);
                None
            }
            Err(error) => Some(format!("Could not start the terminal: {error}")),
        };
        cx.notify();
    }

    fn hide_terminal(&mut self, thread: ThreadId, window: &mut Window, cx: &mut Context<Self>) {
        self.terminal.open.remove(&thread);
        self.focus_message(window, cx);
        cx.notify();
    }

    fn terminal_exited(&mut self, thread: ThreadId, window: &mut Window, cx: &mut Context<Self>) {
        let is_shown = self.active_thread() == Some(thread) && self.terminal.is_open(thread);
        if is_shown && self.terminal.focus.contains_focused(window, cx) {
            self.focus_message(window, cx);
        }
        self.terminal.open.remove(&thread);
        self.sweep(window, cx);
        cx.notify();
    }

    pub(in crate::ui) fn terminal_toggle(
        &self,
        thread: ThreadId,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let is_open = self.terminal.is_open(thread);
        let toggle = icon_button("terminal-toggle", glyph::TERMINAL_WINDOW, None, true);
        labelled(toggle, "Terminal")
            .aria_toggled(if is_open {
                Toggled::True
            } else {
                Toggled::False
            })
            .flex_none()
            .occlude()
            .hoverable_tooltip(tip(TOGGLE_TIP))
            .on_click(cx.listener(move |shell, _, window, cx| {
                if shell.terminal.is_open(thread) {
                    shell.hide_terminal(thread, window, cx);
                } else {
                    shell.show_terminal(thread, window, cx);
                }
            }))
    }

    pub(in crate::ui) fn with_terminal(&self, body: AnyElement, cx: &App) -> AnyElement {
        let shown = self
            .active_thread()
            .filter(|thread| self.terminal.is_open(*thread))
            .and_then(|thread| self.terminal.terminals.read(cx).of(thread).cloned());
        let Some(terminal) = shown else {
            return body;
        };
        let foot = div()
            .size_full()
            .track_focus(&self.terminal.focus)
            .child(terminal);
        split("terminal-split", &self.terminal.split, body, foot).into_any_element()
    }
}
