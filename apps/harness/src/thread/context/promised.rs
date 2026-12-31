use std::collections::BTreeSet;

use super::text::harmless;
use crate::server::work::{Task, TaskKind, TaskState};
use crate::thread::Thread;
use crate::thread::message::MessageId;
use crate::thread::session::SessionState;
use crate::thread::steering::InFlight;
use crate::thread::tool_call::run::RunState;

const TAGS: [&str; 2] = ["worker_report", "worker_runs"];
const NO_REPORT: &str =
    "No report of it comes. run_output reads what its commands printed until then.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Promise {
    pub id: String,
    pub name: String,
    pub told_with: Option<String>,
}

#[derive(Default)]
pub struct GoingRuns {
    going: BTreeSet<String>,
    telling: BTreeSet<String>,
}

fn end_of(state: Option<RunState>) -> &'static str {
    match state {
        Some(RunState::Ok) => "has ended well",
        Some(RunState::Failed | RunState::Refused) => "has failed",
        Some(RunState::Stopped) => "was stopped before its end, by the user or with its session",
        Some(RunState::Asked | RunState::Running | RunState::Lost) | None => {
            "was cut off before its end, because Harness or its server ended"
        }
    }
}

impl SessionState {
    pub(in crate::thread) fn settle_promises(&mut self, read: &[String]) {
        let known = self.sent.iter().rposition(|uuid| read.contains(uuid));
        let lost = &self.sent[known.map_or(0, |at| at + 1)..];
        self.promised.retain_mut(|promise| {
            let told_with = promise.told_with.as_ref();
            if told_with.is_some_and(|uuid| lost.contains(uuid)) {
                promise.told_with = None;
            }
            promise.told_with.is_none()
        });
    }
}

impl Thread {
    pub fn heed_runs(&mut self, tasks: &[Task]) {
        for run in tasks.iter().filter(|task| task.kind == TaskKind::Worker) {
            if run.state == TaskState::Working {
                if self.runs.going.insert(run.id.clone()) {
                    self.promise(run);
                }
            } else {
                self.runs.going.remove(&run.id);
                if run.state == TaskState::Stopped {
                    self.transcript.end_run(&run.id, RunState::Stopped);
                }
            }
        }
    }

    fn promise(&mut self, run: &Task) {
        let Some(session) = &mut self.session else {
            return;
        };
        if session.promised.iter().all(|promise| promise.id != run.id) {
            session.promised.push(Promise {
                id: run.id.clone(),
                name: run.name.clone(),
                told_with: None,
            });
        }
    }

    pub fn end_runs(&mut self, state: RunState) {
        for id in std::mem::take(&mut self.runs.going) {
            self.transcript.end_run(&id, state);
        }
    }

    pub fn keep_promise(&mut self, run: &str) {
        if let Some(session) = &mut self.session {
            session.promised.retain(|promise| promise.id != run);
        }
    }

    pub(in crate::thread) fn drop_ended_promises(&mut self) {
        let going = &self.runs.going;
        if let Some(session) = &mut self.session {
            session
                .promised
                .retain(|promise| going.contains(&promise.id));
        }
    }

    pub fn runs_notice(&mut self) -> Option<String> {
        self.runs.telling.clear();
        let promised = &self.session.as_ref()?.promised;
        let due = promised.iter().filter(|promise| {
            promise.told_with.is_none() && !self.runs.going.contains(&promise.id)
        });
        let mut lines = Vec::new();
        for Promise { id, name, .. } in due {
            let run = self.transcript.worker_run(id);
            let end = end_of(run.map(|run| run.state));
            let name = harmless(name.split_whitespace().collect::<Vec<_>>().join(" "), &TAGS);
            lines.push(format!(
                "The run \u{201C}{name}\u{201D} ({id}) {end}. {NO_REPORT}"
            ));
            self.runs.telling.insert(id.clone());
        }
        let lines = lines.join("\n");
        (!lines.is_empty()).then(|| format!("<worker_runs>\n{lines}\n</worker_runs>"))
    }

    pub(in crate::thread) fn runs_notice_taken(&mut self, id: MessageId) {
        let telling = std::mem::take(&mut self.runs.telling);
        let sent = self.sent.as_ref().filter(|sent| sent.outgoing.id == id);
        let (Some(sent), Some(session)) = (sent, &mut self.session) else {
            return;
        };
        session
            .promised
            .retain(|promise| promise.told_with.is_none());
        for promise in &mut session.promised {
            if telling.contains(&promise.id) {
                promise.told_with = Some(sent.outgoing.uuid.clone());
            }
        }
    }

    pub(in crate::thread) fn runs_notice_refused(&mut self, sent: &InFlight) {
        let promised = self
            .session
            .iter_mut()
            .flat_map(|session| &mut session.promised);
        for promise in promised {
            if promise.told_with.as_ref() == Some(&sent.outgoing.uuid) {
                promise.told_with = None;
            }
        }
    }
}
