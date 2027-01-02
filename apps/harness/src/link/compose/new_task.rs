use serde::Serialize;
use ts_rs::TS;

use super::message_box::{AgentCommand, FoundFiles, MessageBox};
use super::options::Options;
use crate::link::around::cited::Citation;
use crate::link::standing::Composed;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NewTask {
    pub thread: u64,
    pub fork_of: Option<String>,
    pub composed: Composed,
    pub message_box: MessageBox,
    pub options: Option<Options>,
    pub commands: Vec<AgentCommand>,
    pub found_files: Option<FoundFiles>,
    pub citations: Vec<Citation>,
    pub problem: Option<String>,
}

impl NewTask {
    pub fn without_typed(&self) -> Self {
        Self {
            composed: Composed {
                number: self.composed.number,
                ..Composed::default()
            },
            ..self.clone()
        }
    }
}
