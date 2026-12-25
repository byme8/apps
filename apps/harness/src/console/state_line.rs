use gpui::{App, Context, Div, div, prelude::*, px};
use ui_kit_gpui::theme::{palette, space};

use super::Console;
use super::desk::Phase;
use super::log::ending;
use super::parts::{Look, press, problem, small, strong};
use crate::server::ServerState;
use crate::server::manual::{Control, TurnEnd};
use crate::thread::{ThreadId, UNKNOWN_AGENT};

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
    fn said(&self) -> Said {
        let state = &self.desk().state;
        match self.phase {
            Phase::NoThread => return Said::new("Open a thread to play its agent.", ""),
            Phase::Lost => return Said::new("The server has exited. Press Retry in Harness.", ""),
            Phase::Starting => return Said::new("Harness is starting.", ""),
            Phase::Closed => return Said::new("No session is running.", "Playing starts one."),
            Phase::Opening => return Said::new("Harness is opening this thread.", ""),
            Phase::Refused => return self.said_without_session(),
            Phase::Live if !state.living => {
                return Said::new("The session has crashed. Press Retry in Harness.", "");
            }
            Phase::Live => {}
        }
        if let Some(name) = &state.scenario {
            return self.said_while_playing(name);
        }
        if let Some(asked) = self.asked() {
            let next = "Answer in Harness, or press Take back under Running.";
            return Said::new(asked, next);
        }
        if state.in_turn {
            let next = "Use the buttons, or reply below. End turn hands over to Harness.";
            return Said::new("Your turn: you are the agent.", next);
        }
        self.said_between_turns()
    }

    fn said_without_session(&self) -> Said {
        match self.seen.server {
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
        if self.desk().state.paused {
            let next = "Press Next step, Continue or Take over under Scenarios.";
            return Said::new(format!("Paused in {name}."), next);
        }
        Said::new(format!("Playing {name}\u{2026}"), next)
    }

    fn said_between_turns(&self) -> Said {
        let Some(how) = self.desk().ended else {
            return Said::new(START, "");
        };
        let failed = matches!(how, TurnEnd::SignIn | TurnEnd::Failed);
        if failed && !self.seen.takes_message {
            return Said::new(ending(how), PRESS_RETRY);
        }
        Said::new(ending(how), START)
    }

    fn asked(&self) -> Option<String> {
        let requests = &self.desk().state.requests;
        let request = requests.first()?;
        Some(match requests.len() - 1 {
            0 => format!("Harness was asked: {}", request.asked),
            more => format!("Harness was asked: {} And {more} more.", request.asked),
        })
    }

    pub fn agent_of(&self, thread: ThreadId, cx: &App) -> String {
        let agent = self.shell.read(cx).agent_of(thread);
        agent.unwrap_or(UNKNOWN_AGENT).to_string()
    }

    fn thread_line(&self, cx: &App) -> Option<String> {
        let title = self.seen.title.as_ref()?;
        let agent = self.agent_of(self.shown?, cx);
        Some(format!("Thread: {title} \u{b7} {agent}"))
    }

    pub fn state_line(&self, cx: &Context<Self>) -> Div {
        let p = palette();
        let said = self.said();
        let desk = self.desk();
        let thread = self.thread_line(cx);
        let stop = desk.state.scenario.is_some().then(|| {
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
            .children(thread.map(|line| small(line).truncate()))
            .child(strong(said.line))
            .children(desk.answer.clone().map(|answer| div().child(answer)))
            .when(!said.next.is_empty(), |d| d.child(small(said.next)))
            .children(desk.refused.clone().map(problem));
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(space::INSET_PAD))
            .px(px(space::CARD_PAD))
            .py(px(space::INSET_PAD))
            .bg(p.sidebar)
            .border_b_1()
            .border_color(p.line)
            .child(lines)
            .children(stop)
    }
}
