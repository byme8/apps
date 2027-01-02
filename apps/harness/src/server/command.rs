use std::path::PathBuf;

use serde::Serialize;
use serde_json::Value;

use super::event::OptionValue;
use super::harness_call::Called;
use super::manual::{Act, Control, Speed};
use super::small::SmallPurpose;
use crate::guard::told::EndedShell;
use crate::thread::ThreadId;
use crate::thread::message::MessageId;

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "method", content = "params", rename_all = "camelCase")]
pub enum Command {
    Hello {
        version: u32,
    },
    Refresh {},
    Limits {
        harness: String,
    },
    Offer {
        harness: String,
    },
    Create {
        thread: ThreadId,
        harness: String,
        folder: PathBuf,
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        symbols: bool,
    },
    Resume {
        thread: ThreadId,
        harness: String,
        folder: PathBuf,
        session: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        mark: Option<String>,
        sent: Vec<String>,
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        fork: bool,
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        symbols: bool,
    },
    Prompt {
        thread: ThreadId,
        message: MessageId,
        uuid: String,
        text: String,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        images: Vec<PathBuf>,
        #[serde(skip_serializing_if = "Option::is_none")]
        context: Option<String>,
    },
    Found {
        thread: ThreadId,
        lookup: u64,
        text: String,
    },
    Called {
        thread: ThreadId,
        call: u64,
        #[serde(flatten)]
        called: Called,
    },
    AskSmall {
        thread: ThreadId,
        purpose: SmallPurpose,
        harness: String,
        instructions: String,
        text: String,
        form: Value,
        #[serde(skip)]
        request: u64,
    },
    StopSmall {
        thread: ThreadId,
        purpose: SmallPurpose,
    },
    Steer {
        thread: ThreadId,
        message: MessageId,
        uuid: String,
        text: String,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        images: Vec<PathBuf>,
        #[serde(skip_serializing_if = "Option::is_none")]
        context: Option<String>,
    },
    Close {
        thread: ThreadId,
    },
    Answer {
        thread: ThreadId,
        request: u64,
        choice: String,
    },
    Reply {
        thread: ThreadId,
        request: u64,
        answers: Option<Vec<Answer>>,
    },
    SetOption {
        thread: ThreadId,
        option: String,
        value: OptionValue,
    },
    Interrupt {
        thread: ThreadId,
    },
    StopTask {
        thread: ThreadId,
        task: String,
    },
    #[serde(skip)]
    EndProcess {
        pid: i32,
    },
    #[serde(skip)]
    EndShells {
        shells: Vec<EndedShell>,
    },
    Scenarios {},
    Act {
        thread: ThreadId,
        act: Box<Act>,
        speed: Speed,
    },
    Play {
        thread: ThreadId,
        scenario: String,
        speed: Speed,
        #[serde(skip_serializing_if = "Option::is_none")]
        hold: Option<u32>,
        #[serde(skip)]
        opens_turn: bool,
    },
    Playback {
        thread: ThreadId,
        control: Control,
    },
    SaveScenario {
        thread: ThreadId,
        name: String,
        about: String,
    },
    Shutdown {},
}

impl Command {
    pub fn thread(&self) -> Option<ThreadId> {
        match self {
            Command::Create { thread, .. }
            | Command::Resume { thread, .. }
            | Command::Prompt { thread, .. }
            | Command::Found { thread, .. }
            | Command::Called { thread, .. }
            | Command::AskSmall { thread, .. }
            | Command::StopSmall { thread, .. }
            | Command::Steer { thread, .. }
            | Command::Close { thread }
            | Command::Answer { thread, .. }
            | Command::Reply { thread, .. }
            | Command::SetOption { thread, .. }
            | Command::Interrupt { thread }
            | Command::StopTask { thread, .. }
            | Command::Act { thread, .. }
            | Command::Play { thread, .. }
            | Command::Playback { thread, .. }
            | Command::SaveScenario { thread, .. } => Some(*thread),
            Command::Hello { .. }
            | Command::Refresh {}
            | Command::Limits { .. }
            | Command::Offer { .. }
            | Command::EndProcess { .. }
            | Command::EndShells { .. }
            | Command::Scenarios {}
            | Command::Shutdown {} => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Answer {
    pub labels: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other: Option<String>,
}
