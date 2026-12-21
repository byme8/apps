use gpui::{App, Context, Div, div, prelude::*, px};
use ui_kit_gpui::theme::{palette, space};

use super::log::ending;
use super::parts::{Look, press, problem, small, strong};
use super::{Console, Phase};
use crate::server::ServerState;
use crate::server::manual::{Control, TurnEnd};

const START: &str = "Send a message in Harness, or play a scenario.";
const PRESS_RETRY: &str = "Press Retry in Harness to go on.";

struct Said {
    line: String,
    next: String,
}

impl Said {
    fn new(line: impl Into<String>, next: impl Into<String>) -> Self {
        Self {
            line: line.into(),
            next: next.into(),
        }
    }
}

impl Console {
    fn said(&self, cx: &App) -> Said {
        match self.phase {
            Phase::Lost => return Said::new("The server has exited. Press Retry in Harness.", ""),
            Phase::Starting => return Said::new("Harness is starting.", ""),
            Phase::Refused => return self.said_without_session(cx),
            Phase::Live if !self.state.living => {
                return Said::new("The session has crashed. Press Retry in Harness.", "");
            }
            Phase::Live => {}
        }
        if let Some(name) = &self.state.scenario {
            return self.said_while_playing(name);
        }
        if let Some(asked) = self.asked() {
            let next = "Answer in Harness, or press Take back under Running.";
            return Said::new(asked, next);
        }
        if self.state.in_turn {
            let next = "Use the buttons, or reply below. End turn hands over to Harness.";
            return Said::new("Your turn: you are the agent.", next);
        }
        self.said_between_turns(cx)
    }

    fn said_without_session(&self, cx: &App) -> Said {
        match self.shell.read(cx).server_state() {
            ServerState::RuntimeMissing => Said::new(
                "Harness cannot start its server.",
                "Harness says what is missing.",
            ),
            ServerState::Starting | ServerState::Running | ServerState::Failed(_) => Said::new(
                "The session did not start.",
                "Harness says why. Press Retry there.",
            ),
        }
    }

    fn said_while_playing(&self, name: &str) -> Said {
        let next = self.asked().unwrap_or_default();
        if self.state.paused {
            let next = "Press Next step, Continue or Take over under Scenarios.";
            return Said::new(format!("Paused in {name}."), next);
        }
        Said::new(format!("Playing {name}\u{2026}"), next)
    }

    fn said_between_turns(&self, cx: &App) -> Said {
        let Some(how) = self.ended else {
            return Said::new(START, "");
        };
        let failed = matches!(how, TurnEnd::SignIn | TurnEnd::Failed);
        if failed && !self.shell.read(cx).takes_message() {
            return Said::new(ending(how), PRESS_RETRY);
        }
        Said::new(ending(how), START)
    }

    fn asked(&self) -> Option<String> {
        let request = self.state.requests.first()?;
        Some(match self.state.requests.len() - 1 {
            0 => format!("Harness was asked: {}", request.asked),
            more => format!("Harness was asked: {} And {more} more.", request.asked),
        })
    }

    pub fn state_line(&self, cx: &Context<Self>) -> Div {
        let p = palette();
        let said = self.said(cx);
        let stop = self.state.scenario.is_some().then(|| {
            press(
                Look::Plain,
                "stop-playing",
                "Stop playing",
                None,
                cx,
                |console, _, cx| console.control(Control::TakeOver, cx),
            )
        });
        let lines = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(space::MENU_MARGIN))
            .child(strong(said.line))
            .children(self.answer.clone().map(|answer| div().child(answer)))
            .when(!said.next.is_empty(), |d| d.child(small(said.next)))
            .children(self.refused.clone().map(problem));
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(space::INSET_PAD))
            .px(px(space::DIALOG_PAD))
            .py(px(space::INSET_PAD))
            .bg(p.panel)
            .border_t_1()
            .border_b_1()
            .border_color(p.line)
            .child(lines)
            .children(stop)
    }
}
