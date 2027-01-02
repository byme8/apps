use super::talk::Talk;
use super::{Desk, Note, aside};
use crate::harness::{Harness, NotReady};
use crate::server::ServerState;
use crate::server::command::Command;
use crate::server::connection::Connection;
use crate::server::event::{Event, Failure, Update};
use crate::server::manual::ManualEvent;
use crate::server::runtime::{self, Survey};
use crate::thread::ThreadId;
use crate::thread::tool_call::run::RunState;

impl Desk {
    pub(super) fn connect(&mut self) {
        self.connection = None;
        self.server = ServerState::Starting;
        let inbox = self.inbox.clone();
        aside("harness-survey", move || {
            let _ = inbox.send(Note::Surveyed(runtime::survey()));
        });
    }

    pub(super) fn start_server(&mut self, survey: Survey) {
        if self.leaving.is_some() {
            return;
        }
        let runtime = survey.chosen().map(|runtime| runtime.path.clone());
        self.survey = survey;
        let Some(runtime) = runtime else {
            self.server = ServerState::RuntimeMissing;
            self.limits_cut_off();
            let survey = self.survey.clone();
            self.with_each_talk(|talk| talk.not_ready(NotReady::RuntimeMissing(survey.clone())));
            return;
        };
        let data = self.store.folder().to_path_buf();
        let (connection, events) = Connection::start(runtime, data, self.server_args.clone());
        self.connection = Some(connection);
        self.run += 1;
        let (run, inbox) = (self.run, self.inbox.clone());
        aside("harness-events", move || {
            for event in events {
                if inbox.send(Note::Server { run, event }).is_err() {
                    return;
                }
            }
        });
    }

    pub(super) fn route(&mut self, event: Event) {
        let thread = thread_of(&event);
        match event {
            Event::Harnesses(harnesses) => {
                self.offered(harnesses);
                self.manual(ManualEvent::Ready);
            }
            Event::Limits { harness, outcome } => self.limits_told(harness, outcome),
            Event::Offer { harness, options } => self.offer_told(&harness, options),
            Event::Update {
                thread,
                update: Update::Limits { windows },
            } => self.limits_changed(thread, windows),
            Event::Update {
                thread,
                update: update @ (Update::Tasks { .. } | Update::Process { .. }),
            } => self.background_told(thread, update),
            Event::Update {
                update: Update::RunShells { shells },
                ..
            } => self.end_shells(shells),
            Event::Processes(survivors) => self.processes_told(survivors),
            Event::TaskKept { thread, task } => self.task_kept(thread, &task),
            Event::Manual(event) => self.manual(event),
            Event::Sorted {
                thread,
                request,
                outcome,
            } => self.sorted(thread, request, outcome),
            Event::Closed { reason } => self.lost(reason),
            event => {
                let Some(thread) = thread else {
                    return;
                };
                self.limits_after(thread, &event);
                match event {
                    Event::Ended { .. } => {
                        self.background.agent_ended(thread);
                        self.with_thread(thread, |talk| talk.end_runs(RunState::Stopped));
                    }
                    Event::Taken { .. } => self.background.went_on(thread),
                    _ => {}
                }
                let has_ended = matches!(event, Event::Ended { .. });
                let has_opened = matches!(event, Event::Opened { .. });
                self.with_thread(thread, |talk| talk.apply(event));
                self.tend_anew(thread);
                if has_opened {
                    self.manual(ManualEvent::Started(thread));
                }
                if has_ended {
                    self.drop_closed();
                }
            }
        }
    }

    fn offered(&mut self, harnesses: Vec<Harness>) {
        if self.leaving.is_some() {
            return;
        }
        self.server = ServerState::Running;
        self.harnesses_checked();
        self.harnesses = harnesses;
        self.list_is_old();
        self.sorting.wake();
        self.choose_harnesses();
        self.renew_main();
        self.tell_names();
        let talks: Vec<ThreadId> = self.talks.keys().copied().collect();
        for thread in talks {
            self.equip(thread);
        }
        self.start_what_is_due();
        self.check_limits_of_offered();
        self.ask_offers();
    }

    pub(super) fn supply(&mut self, thread: ThreadId) {
        match self.server {
            ServerState::Running => self.equip(thread),
            ServerState::Starting => {}
            ServerState::Failed(_) => self.connect(),
            ServerState::RuntimeMissing => {
                let missing = NotReady::RuntimeMissing(self.survey.clone());
                self.with_thread(thread, |talk| talk.not_ready(missing));
            }
        }
    }

    pub(super) fn reconnect(&mut self) {
        match (&self.connection, &self.server) {
            (Some(connection), _) => connection.send(Command::Refresh {}),
            (None, ServerState::Starting) => {}
            (None, _) => self.connect(),
        }
    }

    pub(super) fn equip(&mut self, thread: ThreadId) {
        let record = self.store.thread(thread);
        let record = record.or_else(|| self.forks.record(thread));
        let Some(record) = record.filter(|_| self.server == ServerState::Running) else {
            return;
        };
        if self.is_unknown(record) {
            self.with_thread(thread, Talk::close);
            return;
        }
        let mut offered = self.harnesses.iter();
        let harness = offered.find(|harness| harness.id == record.harness);
        let harness = harness.cloned();
        let symbols = self.store.saved().symbols_from(&record.folder).is_some();
        let connection = self.connection.clone();
        let outfit = self.outfit_of(record);
        self.with_thread(thread, |talk| {
            talk.heed_symbols(symbols);
            talk.set_harness(harness);
            talk.fit_out(outfit);
            talk.set_connection(connection);
        });
    }

    fn lost(&mut self, reason: Failure) {
        self.connection = None;
        self.server = ServerState::Failed(reason.message.clone());
        self.harnesses_checked();
        self.limits_cut_off();
        self.sorting_cut_off();
        self.background.server_ended();
        self.manual(ManualEvent::Lost);
        self.give_up_pages("The agent server ended.");
        self.with_each_talk(|talk| {
            let reason = reason.clone();
            talk.set_connection(None);
            talk.end_runs(RunState::Lost);
            talk.apply(Event::Closed { reason });
        });
        self.drop_closed();
    }
}

fn thread_of(event: &Event) -> Option<ThreadId> {
    match event {
        Event::Harnesses(_)
        | Event::Limits { .. }
        | Event::Offer { .. }
        | Event::Processes(_)
        | Event::Manual(_)
        | Event::Closed { .. } => None,
        Event::Opening { thread }
        | Event::Opened { thread, .. }
        | Event::Taken { thread, .. }
        | Event::SteerRefused { thread, .. }
        | Event::TaskKept { thread, .. }
        | Event::Update { thread, .. }
        | Event::OptionAnswered { thread, .. }
        | Event::RequestAnswered { thread, .. }
        | Event::SmallAnswered { thread, .. }
        | Event::Sorted { thread, .. }
        | Event::Ended { thread } => Some(*thread),
    }
}
