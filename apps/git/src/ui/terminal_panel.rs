use gpui::{AnyElement, Axis, Context, Entity, Focusable, Subscription, Window, div, prelude::*};
use ui_kit_gpui::split::{SplitState, split};
use ui_kit_terminal::{Terminal, TerminalEvent, TerminalOptions};

use super::shell::Shell;

const BODY_RATIO: f32 = 0.65;
const MIN_BODY: f32 = 160.0;
const MIN_TERMINAL: f32 = 120.0;

pub struct TerminalPanel {
    pub open: bool,
    pub terminal: Option<(Entity<Terminal>, Subscription)>,
    pub split: SplitState,
}

impl Default for TerminalPanel {
    fn default() -> Self {
        TerminalPanel {
            open: false,
            terminal: None,
            split: SplitState::ratio(Axis::Vertical, BODY_RATIO, MIN_BODY, MIN_TERMINAL),
        }
    }
}

impl Shell {
    pub fn toggle_terminal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let focused = self
            .terminal
            .terminal
            .as_ref()
            .is_some_and(|(t, _)| t.focus_handle(cx).is_focused(window));
        if self.terminal.open && focused {
            self.terminal.open = false;
            window.focus(&self.focus, cx);
        } else if let Some(terminal) = self.ensure_terminal(cx) {
            self.terminal.open = true;
            window.focus(&terminal.focus_handle(cx), cx);
        }
        cx.notify();
    }

    fn ensure_terminal(&mut self, cx: &mut Context<Self>) -> Option<Entity<Terminal>> {
        if let Some((terminal, _)) = &self.terminal.terminal {
            return Some(terminal.clone());
        }
        let cwd = self
            .repo
            .clone()
            .or_else(|| self.workspace.as_ref().map(|w| w.root.clone()));
        let options = TerminalOptions {
            cwd,
            ..TerminalOptions::default()
        };
        match Terminal::spawn(&options, cx) {
            Ok(terminal) => {
                let subscription = cx.subscribe(&terminal, |shell, _, event, cx| {
                    if *event == TerminalEvent::Exited {
                        shell.terminal.terminal = None;
                        shell.terminal.open = false;
                    }
                    cx.notify();
                });
                self.terminal.terminal = Some((terminal.clone(), subscription));
                Some(terminal)
            }
            Err(e) => {
                self.ops.note = Some((format!("Could not start the terminal: {e}"), true));
                None
            }
        }
    }

    pub fn body_with_terminal(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let body = div().flex_1().min_h_0().flex().child(self.body(window, cx));
        let Some((terminal, _)) = self
            .terminal
            .terminal
            .as_ref()
            .filter(|_| self.terminal.open)
        else {
            return body.into_any_element();
        };
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .child(split(
                "terminal-split",
                &self.terminal.split,
                body.size_full(),
                terminal.clone(),
            ))
            .into_any_element()
    }
}
