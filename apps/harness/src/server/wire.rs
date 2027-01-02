use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::command::Command;
use super::event::{ConfigOption, Event, FailureKind, Refused, SessionFailure, Update};
use super::manual::{HeardNow, ManualEvent, ScenarioInfo};
use super::small::SmallFailure;
use crate::harness::Harness;
use crate::limits::{Limits, LimitsProblem};
use crate::thread::ThreadId;

pub const PROTOCOL_VERSION: u32 = 24;

const UNREADABLE_REQUEST: &str = "The agent asked for something that could not be read, so the turn was stopped. Press Retry, then send your message again.";
const UNREADABLE_END: &str =
    "The turn ended, but how it ended could not be read. Press Retry to go on.";
const UNREADABLE_FAILURE: &str =
    "The agent failed, but the reason could not be read. Press Retry to start a new conversation.";

#[derive(Serialize)]
pub struct Request<'a> {
    pub id: u64,
    #[serde(flatten)]
    pub command: &'a Command,
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum Frame {
    Update(ThreadUpdate),
    Manual(ManualFrame),
    Answer { id: u64, result: Value },
    Refusal { id: u64, error: WireError },
}

#[derive(Deserialize)]
#[serde(tag = "event", content = "data", rename_all = "camelCase")]
pub enum ManualUpdate {
    Heard(HeardNow),
}

#[derive(Deserialize)]
pub struct ManualFrame {
    pub thread: ThreadId,
    #[serde(flatten)]
    pub update: ManualUpdate,
}

#[derive(Deserialize)]
pub struct ThreadUpdate {
    pub thread: ThreadId,
    #[serde(flatten)]
    pub update: Update,
}

#[derive(Deserialize)]
pub struct WireError {
    code: String,
    pub message: String,
    #[serde(default)]
    detail: String,
}

impl WireError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            code: "agent".into(),
            message: message.into(),
            detail: String::new(),
        }
    }
}

#[derive(Deserialize)]
pub struct Envelope {
    pub id: Option<u64>,
    pub thread: Option<ThreadId>,
    pub event: Option<String>,
}

#[derive(Deserialize)]
struct Offered {
    harnesses: Vec<Harness>,
}

#[derive(Deserialize)]
struct Scenarios {
    scenarios: Vec<ScenarioInfo>,
}

#[derive(Deserialize)]
struct ToldLimits {
    limits: Limits,
}

#[derive(Deserialize)]
struct Changed {
    options: Vec<ConfigOption>,
}

fn read<T: DeserializeOwned>(outcome: Result<Value, WireError>) -> Result<T, WireError> {
    serde_json::from_value(outcome?).map_err(|e| {
        WireError::new(format!(
            "The answer of the agent server was not understood: {e}."
        ))
    })
}

fn failed(thread: ThreadId, error: WireError, session_ended: bool) -> Event {
    let kind = match error.code.as_str() {
        "signIn" => FailureKind::SignIn,
        "folder" => FailureKind::Folder,
        "sessionGone" => FailureKind::Gone,
        _ => FailureKind::Agent,
    };
    Event::Update {
        thread,
        update: Update::Failed {
            failure: SessionFailure {
                kind,
                message: error.message,
                detail: error.detail,
                session_ended,
            },
            unread: None,
        },
    }
}

pub fn unreadable(thread: ThreadId, event: &str) -> Option<Event> {
    let (message, session_ended) = match event {
        "permission" | "question" => (UNREADABLE_REQUEST, false),
        "turnEnded" => (UNREADABLE_END, false),
        "failed" => (UNREADABLE_FAILURE, true),
        _ => return None,
    };
    Some(failed(thread, WireError::new(message), session_ended))
}

pub fn offered(outcome: Result<Value, WireError>) -> Result<Event, String> {
    match read::<Offered>(outcome) {
        Ok(Offered { harnesses }) => Ok(Event::Harnesses(harnesses)),
        Err(e) => Err(format!(
            "The list of agents could not be read. {} Press Retry to start the agent server again.",
            e.message
        )),
    }
}

pub fn answered(command: Command, outcome: Result<Value, WireError>) -> Option<Event> {
    match command {
        Command::Create { thread, .. } | Command::Resume { thread, .. } => {
            Some(match read(outcome) {
                Ok(opened) => Event::Opened { thread, opened },
                Err(e) => failed(thread, e, true),
            })
        }
        Command::Prompt {
            thread, message, ..
        } => Some(match outcome {
            Ok(_) => Event::Taken { thread, message },
            Err(error) => {
                let session_ended = error.code == "unknownThread";
                failed(thread, error, session_ended)
            }
        }),
        Command::Steer {
            thread, message, ..
        } => Some(match outcome {
            Ok(_) => Event::Taken { thread, message },
            Err(error) => Event::SteerRefused {
                thread,
                message,
                problem: (error.code != "noTurn").then_some(error.message),
            },
        }),
        Command::SetOption { thread, option, .. } => Some(Event::OptionAnswered {
            thread,
            option,
            outcome: read::<Changed>(outcome)
                .map(|changed| changed.options)
                .map_err(|e| e.message),
        }),
        Command::Answer {
            thread, request, ..
        }
        | Command::Reply {
            thread, request, ..
        } => Some(Event::RequestAnswered {
            thread,
            request,
            refused: outcome.err().map(|e| Refused {
                still_open: e.code == "badRequest",
                message: e.message,
            }),
        }),
        Command::Hello { .. }
        | Command::Refresh {}
        | Command::Interrupt { .. }
        | Command::Found { .. }
        | Command::Called { .. }
        | Command::StopSmall { .. }
        | Command::EndProcess { .. }
        | Command::EndShells { .. }
        | Command::Shutdown {} => None,
        Command::StopTask { thread, task } => {
            outcome.err()?;
            Some(Event::TaskKept { thread, task })
        }
        Command::AskSmall {
            thread, request, ..
        } => Some(Event::SmallAnswered {
            thread,
            request,
            outcome: outcome
                .map(|mut result| result.get_mut("answer").map_or(Value::Null, Value::take))
                .map_err(|e| SmallFailure::of(&e.code, e.message)),
        }),
        Command::Limits { harness } => Some(Event::Limits {
            harness,
            outcome: read::<ToldLimits>(outcome)
                .map(|told| told.limits)
                .map_err(|e| match e.code.as_str() {
                    "signIn" => LimitsProblem::SignIn,
                    _ => LimitsProblem::Failed,
                }),
        }),
        Command::Offer { harness } => read::<Changed>(outcome)
            .ok()
            .map(|Changed { options }| Event::Offer { harness, options }),
        Command::Close { thread } => Some(Event::Ended { thread }),
        Command::Play {
            thread,
            opens_turn: true,
            ..
        } => Some(failed(thread, outcome.err()?, false)),
        Command::Play { thread, .. }
        | Command::Act { thread, .. }
        | Command::Playback { thread, .. } => {
            let refused = ManualEvent::Refused {
                thread,
                problem: outcome.err()?.message,
            };
            Some(Event::Manual(refused))
        }
        Command::Scenarios {} => {
            let Scenarios { scenarios } = read(outcome).ok()?;
            Some(Event::Manual(ManualEvent::Scenarios(scenarios)))
        }
        Command::SaveScenario { .. } => Some(Event::Manual(match read::<Scenarios>(outcome) {
            Ok(Scenarios { scenarios }) => ManualEvent::Saved(scenarios),
            Err(e) => ManualEvent::SaveRefused(e.message),
        })),
    }
}
