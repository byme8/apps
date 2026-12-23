mod clock;
mod desk;
mod form;
mod kinds;
mod log;
mod parts;
mod reply;
mod running;
mod save;
mod scenarios;
mod state_line;
mod view;
pub mod window;

use std::collections::{HashMap, VecDeque};

use gpui::{App, Context, Entity, ScrollHandle, SharedString, Subscription, Window};
use ui_kit_gpui::chrome::TitleBarState;
use ui_kit_gpui::frame;

use crate::server::ServerState;
use crate::server::command::Command;
use crate::server::manual::{Act, Control, ManualEvent};
use crate::thread::ThreadId;
use crate::ui::pane::by_hand::ByHand;
use crate::ui::shell::Shell;
use crate::ui::sidebar::model::title_of;
use desk::{Desk, Phase};
use parts::Why;
use reply::Reply;
use scenarios::Scenarios;

struct Seen {
    title: Option<SharedString>,
    server: ServerState,
    takes_message: bool,
}

pub struct Console {
    shell: Entity<Shell>,
    seen: Seen,
    shown: Option<ThreadId>,
    phase: Phase,
    desks: HashMap<ThreadId, Desk>,
    blank: Desk,
    saving: VecDeque<ThreadId>,
    scenarios: Scenarios,
    reply: Reply,
    title: TitleBarState,
    scroll: ScrollHandle,
    _subscriptions: [Subscription; 3],
}

impl Console {
    pub fn new(shell: Entity<Shell>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let subscriptions = [
            cx.subscribe_in(&shell, window, |console, _, event, window, cx| {
                console.receive(event, cx);
                console.follow(window, cx);
            }),
            cx.observe_in(&shell, window, |console, _, window, cx| {
                console.follow(window, cx);
            }),
            frame::follow(window, cx),
        ];
        let reply = Reply::new(cx);
        reply.focus(window, cx);
        Self {
            shell,
            seen: Seen {
                title: None,
                server: ServerState::Starting,
                takes_message: false,
            },
            shown: None,
            phase: Phase::Starting,
            desks: HashMap::new(),
            blank: Desk::default(),
            saving: VecDeque::new(),
            scenarios: Scenarios::new(window, cx),
            reply,
            title: TitleBarState::default(),
            scroll: ScrollHandle::new(),
            _subscriptions: subscriptions,
        }
    }

    #[cfg(test)]
    pub fn settled(&self, cx: &App) -> bool {
        let is_known = !self.scenarios.list.is_empty();
        let rests = matches!(
            self.phase,
            Phase::Closed | Phase::Live | Phase::Gone | Phase::NoThread
        );
        rests && is_known && self.shell.read(cx).prompted()
    }

    fn desk(&self) -> &Desk {
        self.shown
            .and_then(|thread| self.desks.get(&thread))
            .unwrap_or(&self.blank)
    }

    fn desk_mut(&mut self) -> &mut Desk {
        match self.shown {
            Some(thread) => self.desk_of(thread),
            None => &mut self.blank,
        }
    }

    fn desk_of(&mut self, thread: ThreadId) -> &mut Desk {
        self.desks.entry(thread).or_default()
    }

    fn receive(&mut self, event: &ManualEvent, cx: &mut Context<Self>) {
        match event {
            ManualEvent::Ready => self.send(Command::Scenarios {}, cx),
            ManualEvent::Started(thread) => {
                self.desk_of(*thread).start(cx);
                self.follow_log_of(*thread);
            }
            ManualEvent::Heard { thread, now } => {
                let runs_more = self.desk_of(*thread).hear(now, cx);
                if runs_more && self.shown == Some(*thread) {
                    self.show_running();
                }
                if now.what.is_some() {
                    self.follow_log_of(*thread);
                }
            }
            ManualEvent::Scenarios(known) => self.scenarios.list.clone_from(known),
            ManualEvent::Saved(known) => {
                self.scenarios.list.clone_from(known);
                self.saved(cx);
            }
            ManualEvent::SaveRefused(problem) => self.save_refused(problem),
            ManualEvent::Refused { thread, problem } => {
                self.desk_of(*thread).refused = Some(problem.clone());
            }
            ManualEvent::Lost => {
                self.saving.clear();
                for desk in self.desks.values_mut() {
                    desk.lose_server(cx);
                }
                self.follow_log();
            }
        }
    }

    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let shell = self.shell.read(cx);
        let shown = shell.active_thread();
        let state = shell
            .active_pane()
            .map(|pane| pane.read(cx).thread().state());
        self.seen = Seen {
            title: shown.and_then(|thread| shell.record(thread)).map(title_of),
            server: shell.server_state().clone(),
            takes_message: shell.takes_message(cx),
        };
        let is_starting = self.seen.server == ServerState::Starting;
        self.desks
            .retain(|thread, _| shell.record(*thread).is_some());
        let has_switched = self.shown != shown;
        self.shown = shown;
        let phase = match (shown, state) {
            (None, _) => Phase::NoThread,
            (Some(_), None) => Phase::Opening,
            (Some(_), Some(state)) => self.desk_mut().follow(state),
        };
        self.phase = match phase {
            Phase::Closed | Phase::Opening if is_starting => Phase::Starting,
            phase => phase,
        };
        self.reply.enable(self.why_not_act().is_none(), cx);
        if has_switched {
            self.reply.close_menu();
            self.reply.focus(window, cx);
        }
        cx.notify();
    }

    fn note(&mut self, line: impl Into<String>) {
        self.desk_mut().log.note(line);
        self.follow_log();
    }

    fn follow_log_of(&self, thread: ThreadId) {
        if self.shown == Some(thread) {
            self.follow_log();
        }
    }

    fn send(&self, command: Command, cx: &App) {
        self.shell.read(cx).command(command);
    }

    fn act(&mut self, act: Act, cx: &mut App) {
        let desk = self.desk_mut();
        desk.refused = None;
        desk.answer = None;
        let act = ByHand::Act {
            act: Box::new(act),
            speed: self.scenarios.speed,
        };
        self.shell.update(cx, |shell, cx| shell.by_hand(act, cx));
    }

    fn control(&self, control: Control, cx: &App) {
        if let Some(thread) = self.shown {
            self.send(Command::Playback { thread, control }, cx);
        }
    }

    fn why_blocked(&self) -> Why {
        match self.phase {
            Phase::NoThread => Some("Open a thread in Harness first"),
            Phase::Starting => Some("Harness is still starting"),
            Phase::Opening => Some("Harness is still opening the thread"),
            Phase::Refused => Some("The session did not start. Harness says why"),
            Phase::Gone => Some("The conversation is gone. Open another thread in Harness"),
            Phase::Lost => Some("The server has exited. Press Retry in Harness"),
            Phase::Live if !self.desk().state.living => {
                Some("The session has crashed. Press Retry in Harness")
            }
            Phase::Closed | Phase::Live => None,
        }
    }

    fn why_not_act(&self) -> Why {
        let playing = self.desk().state.scenario.is_some();
        self.why_blocked()
            .or_else(|| playing.then_some("A scenario is playing. Press Stop playing first"))
    }

    fn why_not_play(&self) -> Why {
        let retry = !self.desk().state.in_turn && !self.seen.takes_message;
        self.why_not_act()
            .or_else(|| retry.then_some("Press Retry in Harness first"))
    }

    fn why_not_end(&self) -> Why {
        let idle = !self.desk().state.in_turn;
        self.why_not_act()
            .or_else(|| idle.then_some("Send a message in Harness first"))
    }
}
