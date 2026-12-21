use std::path::PathBuf;

use serde::Serialize;

use super::event::OptionValue;
use super::manual::{Act, Control, Speed};
use crate::thread::ThreadId;

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "method", content = "params", rename_all = "camelCase")]
pub enum Command {
    Hello {
        version: u32,
    },
    Refresh {},
    Create {
        thread: ThreadId,
        harness: String,
        folder: PathBuf,
    },
    Prompt {
        thread: ThreadId,
        text: String,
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Answer {
    pub labels: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other: Option<String>,
}
