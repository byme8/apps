mod clock;
mod form;
mod kinds;
mod log;
mod parts;
mod plan_form;
mod question_form;
mod reply;
mod running;
mod save;
mod scenarios;
mod state_line;
mod tool_form;
mod view;
pub mod window;

use gpui::{App, Context, Entity, ScrollHandle, Subscription, Window};
use ui_kit_gpui::chrome::TitleBarState;
use ui_kit_gpui::frame;

use crate::server::command::Command;
use crate::server::manual::{Act, Control, Heard, HeardNow, ManualEvent, ManualState, TurnEnd};
use crate::ui::shell::Shell;
use form::Form;
use log::Log;
use parts::Why;
use reply::Reply;
use running::Outputs;
use save::SaveForm;
use scenarios::Scenarios;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Starting,
    Refused,
    Live,
    Lost,
}

pub struct Console {
    shell: Entity<Shell>,
    phase: Phase,
    state: ManualState,
    ended: Option<TurnEnd>,
    answer: Option<String>,
    refused: Option<String>,
    scenarios: Scenarios,
    form: Option<Form>,
    outputs: Outputs,
    log: Log,
    save: Option<SaveForm>,
    reply: Reply,
    title: TitleBarState,
    scroll: ScrollHandle,
    _subscriptions: [Subscription; 3],
}

impl Console {
    pub fn new(shell: Entity<Shell>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let subscriptions = [
            cx.subscribe(&shell, |console, _, event, cx| console.receive(event, cx)),
            cx.observe(&shell, |console, shell, cx| {
                console.follow_start(shell.read(cx).has_failed());
                cx.notify();
            }),
            frame::follow(window, cx),
        ];
        let reply = Reply::new(cx);
        reply.focus(window, cx);
        Self {
            shell,
            phase: Phase::Starting,
            state: ManualState::default(),
            ended: None,
            answer: None,
            refused: None,
            scenarios: Scenarios::new(window, cx),
            form: None,
            outputs: Outputs::default(),
            log: Log::default(),
            save: None,
            reply,
            title: TitleBarState::default(),
            scroll: ScrollHandle::new(),
            _subscriptions: subscriptions,
        }
    }

    #[cfg(test)]
    pub fn settled(&self, cx: &App) -> bool {
        let is_known = !self.scenarios.list.is_empty();
        self.phase == Phase::Live && is_known && self.shell.read(cx).prompted()
    }

    fn receive(&mut self, event: &ManualEvent, cx: &mut Context<Self>) {
        match event {
            ManualEvent::Ready => {
                if self.phase == Phase::Lost {
                    self.phase = Phase::Starting;
                }
                self.send(Command::Scenarios {}, cx);
            }
            ManualEvent::Started => self.start(cx),
            ManualEvent::Heard(now) => self.hear(now, cx),
            ManualEvent::Scenarios(known) => self.scenarios.list.clone_from(known),
            ManualEvent::Saved(known) => {
                self.scenarios.list.clone_from(known);
                self.saved(cx);
            }
            ManualEvent::SaveRefused(problem) => {
                if let Some(save) = &mut self.save {
                    save.problem = Some(problem.clone());
                }
            }
            ManualEvent::Refused(problem) => self.refused = Some(problem.clone()),
            ManualEvent::Lost => {
                self.phase = Phase::Lost;
                self.forget_turn();
                self.replace_state(ManualState::default(), cx);
                self.note("The server has exited.");
            }
        }
        cx.notify();
    }

    fn follow_start(&mut self, has_failed: bool) {
        self.phase = match self.phase {
            Phase::Starting | Phase::Refused if has_failed => Phase::Refused,
            Phase::Refused => Phase::Starting,
            phase => phase,
        };
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        self.phase = Phase::Live;
        self.forget_turn();
        let living = ManualState {
            living: true,
            ..ManualState::default()
        };
        self.replace_state(living, cx);
        self.note("A new session has started.");
    }

    fn note(&mut self, line: impl Into<String>) {
        self.log.note(line);
        self.follow_log();
    }

    fn forget_turn(&mut self) {
        self.ended = None;
        self.answer = None;
        self.refused = None;
    }

    fn hear(&mut self, now: &HeardNow, cx: &mut Context<Self>) {
        self.refused = None;
        if now.state.in_turn && !self.state.in_turn {
            self.forget_turn();
        }
        self.replace_state(now.state.clone(), cx);
        let Some(what) = &now.what else {
            return;
        };
        match what {
            Heard::Message { .. } => self.forget_turn(),
            Heard::Answer { .. } | Heard::Reply { .. } => {
                self.answer = Some(log::line_for(what));
            }
            Heard::Ended { how } => {
                self.answer = None;
                self.ended = Some(*how);
            }
            Heard::Option { .. } | Heard::Stop {} => {}
        }
        self.log.hear(what);
        self.follow_log();
    }

    fn replace_state(&mut self, state: ManualState, cx: &mut Context<Self>) {
        self.outputs.follow(&state.tools, cx);
        let running = |state: &ManualState| state.requests.len() + state.tools.len();
        if state.scenario.is_none() && running(&state) > running(&self.state) {
            self.show_running();
        }
        self.state = state;
        self.reply.enable(self.why_not_act().is_none(), cx);
    }

    fn send(&self, command: Command, cx: &App) {
        self.shell.read(cx).command(command);
    }

    fn act(&mut self, act: Act, cx: &App) {
        self.refused = None;
        self.answer = None;
        let command = Command::Act {
            thread: self.shell.read(cx).thread_id(),
            act: Box::new(act),
            speed: self.scenarios.speed,
        };
        self.send(command, cx);
    }

    fn control(&self, control: Control, cx: &App) {
        let thread = self.shell.read(cx).thread_id();
        self.send(Command::Playback { thread, control }, cx);
    }

    fn why_blocked(&self) -> Why {
        match self.phase {
            Phase::Starting => Some("Harness is still starting"),
            Phase::Refused => Some("The session did not start. Harness says why"),
            Phase::Lost => Some("The server has exited. Press Retry in Harness"),
            Phase::Live if !self.state.living => {
                Some("The session has crashed. Press Retry in Harness")
            }
            Phase::Live => None,
        }
    }

    fn why_not_act(&self) -> Why {
        let playing = self.state.scenario.is_some();
        self.why_blocked()
            .or_else(|| playing.then_some("A scenario is playing. Press Stop playing first"))
    }

    fn why_not_play(&self, cx: &App) -> Why {
        let retry = !self.state.in_turn && !self.shell.read(cx).takes_message();
        self.why_not_act()
            .or_else(|| retry.then_some("Press Retry in Harness first"))
    }

    fn why_not_end(&self) -> Why {
        let idle = !self.state.in_turn;
        self.why_not_act()
            .or_else(|| idle.then_some("Send a message in Harness first"))
    }
}
