use std::path::PathBuf;

use flume::Receiver;
use gpui::{App, Context, EventEmitter, Subscription, Task, Window, prelude::*};
use ui_kit_gpui::chrome::TitleBarState;
use ui_kit_gpui::frame;
use ui_kit_gpui::text_field::TextFieldEvent;

use super::cite::Cite;
use super::composer::Composer;
use super::conversation::Conversation;
use super::options_bar::OptionsBar;
use crate::args::{Args, ServerArgs};
use crate::harness::{Harness, NotReady};
use crate::server::ServerState;
use crate::server::command::Command;
use crate::server::connection::Connection;
use crate::server::event::Event;
use crate::server::manual::ManualEvent;
use crate::server::runtime::{self, Survey};
use crate::thread::state::{Problem, State};
use crate::thread::{Thread, ThreadId};

const DEV_PROMPT: &str = "HARNESS_DEV_PROMPT";
const UNKNOWN_AGENT: &str = "the agent";

pub struct Shell {
    pub(super) harness: Option<Harness>,
    pub(super) harnesses: Vec<Harness>,
    pub(super) survey: Survey,
    pub(super) server: ServerState,
    pub(super) folder: PathBuf,
    pub(super) roots: Vec<PathBuf>,
    pub(super) thread: Thread,
    pub(super) connection: Option<Connection>,
    pub(super) conversation: Conversation,
    pub(super) composer: Composer,
    pub(super) options: OptionsBar,
    pub(super) cite: Cite,
    pub(super) title: TitleBarState,
    pub(super) has_console: bool,
    server_args: ServerArgs,
    dev_prompt: Option<String>,
    checking: bool,
    link: Option<Task<()>>,
    _subscriptions: [Subscription; 2],
}

impl EventEmitter<ManualEvent> for Shell {}

impl Shell {
    pub fn new(args: Args, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let Args {
            folder,
            server,
            has_console,
        } = args;
        let composer = Composer::new(UNKNOWN_AGENT, cx);
        let edits = cx.subscribe(composer.field(), |shell, _, event, cx| match event {
            TextFieldEvent::Submit => shell.send(cx),
            TextFieldEvent::Changed | TextFieldEvent::Cancel => cx.notify(),
        });
        window.focus(&composer.focus_handle(cx), cx);
        let roots = std::iter::once(folder.clone())
            .chain(folder.canonicalize())
            .collect();
        let mut shell = Self {
            harness: None,
            harnesses: Vec::new(),
            survey: Survey::default(),
            server: ServerState::Starting,
            folder,
            roots,
            thread: Thread::new(ThreadId(1)),
            connection: None,
            conversation: Conversation::new(),
            composer,
            options: OptionsBar::default(),
            cite: Cite::default(),
            title: TitleBarState::default(),
            has_console,
            server_args: server,
            dev_prompt: std::env::var(DEV_PROMPT).ok(),
            checking: false,
            link: None,
            _subscriptions: [edits, frame::follow(window, cx)],
        };
        shell.connect(cx);
        shell
    }

    #[cfg(test)]
    pub fn settled(&self) -> bool {
        match self.thread.state() {
            State::Starting | State::Working => false,
            State::Idle | State::Waiting => self.prompted(),
            State::Failed(_) => true,
        }
    }

    #[cfg(test)]
    pub fn prompted(&self) -> bool {
        self.dev_prompt.is_none()
    }

    pub(super) fn agent(&self) -> String {
        let harness = self.harness.as_ref();
        harness.map_or(UNKNOWN_AGENT, |h| &h.name).to_string()
    }

    pub(super) fn checking(&self) -> bool {
        self.checking || self.server == ServerState::Starting
    }

    pub(super) fn check_again(&mut self, cx: &mut Context<Self>) {
        if self.checking() {
            return;
        }
        match &self.connection {
            Some(connection) => {
                self.checking = true;
                connection.send(Command::Refresh {});
                cx.notify();
            }
            None => self.retry(cx),
        }
    }

    pub(super) fn connect(&mut self, cx: &mut Context<Self>) {
        self.connection = None;
        self.server = ServerState::Starting;
        self.link = Some(cx.spawn(async move |shell, cx| {
            let survey = cx.background_spawn(async { runtime::survey() }).await;
            let Ok(Some(events)) = shell.update(cx, |shell, cx| shell.start(survey, cx)) else {
                return;
            };
            while let Ok(first) = events.recv_async().await {
                let batch: Vec<Event> = std::iter::once(first).chain(events.try_iter()).collect();
                if shell
                    .update(cx, |shell, cx| shell.apply(batch, cx))
                    .is_err()
                {
                    return;
                }
            }
        }));
    }

    fn start(&mut self, survey: Survey, cx: &mut Context<Self>) -> Option<Receiver<Event>> {
        cx.notify();
        let runtime = survey.chosen().map(|runtime| runtime.path.clone());
        self.survey = survey;
        let Some(runtime) = runtime else {
            self.server = ServerState::RuntimeMissing;
            let missing = NotReady::RuntimeMissing(self.survey.clone());
            self.thread.not_ready(missing);
            return None;
        };
        let (connection, events) = Connection::start(runtime, self.server_args.clone());
        let quitting = connection.clone();
        App::on_app_quit(cx, move |_| {
            quitting.stop();
            async {}
        })
        .detach();
        self.connection = Some(connection);
        Some(events)
    }

    fn offered(&mut self, harnesses: Vec<Harness>, cx: &mut Context<Self>) {
        let was_ready = self.harness.as_ref().is_some_and(|h| h.problem().is_none());
        let session_asked = self.server == ServerState::Running && was_ready;
        self.server = ServerState::Running;
        self.checking = false;
        self.harness = harnesses.first().cloned();
        self.harnesses = harnesses;
        let agent = self.agent();
        self.composer.address(&agent, cx);
        if matches!(self.thread.state(), State::Failed(Problem::NotReady(_))) {
            self.thread.retry(&agent);
        }
        if session_asked || *self.thread.state() != State::Starting {
            return;
        }
        match self.harness.as_ref().and_then(Harness::problem) {
            Some(reason) => self.thread.not_ready(reason),
            None => self.new_session(),
        }
    }

    fn apply(&mut self, batch: Vec<Event>, cx: &mut Context<Self>) {
        for event in batch {
            let event = match event {
                Event::Harnesses(harnesses) => {
                    self.offered(harnesses, cx);
                    cx.emit(ManualEvent::Ready);
                    continue;
                }
                Event::Manual(said) => {
                    cx.emit(said);
                    continue;
                }
                event => event,
            };
            if let Event::Created { .. } = &event {
                cx.emit(ManualEvent::Started);
            }
            if let Event::Closed { reason } = &event {
                self.connection = None;
                self.checking = false;
                self.server = ServerState::Failed(reason.message.clone());
                cx.emit(ManualEvent::Lost);
            }
            if let Some(refused) = self.thread.apply(event) {
                self.give_back(refused, cx);
            }
        }
        if *self.thread.state() == State::Idle
            && let Some(prompt) = self.dev_prompt.take()
        {
            self.submit(&prompt);
        }
        cx.notify();
    }
}
