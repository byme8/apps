use ts_rs::{Config, TS};

use super::declared;
use crate::link::compose::message_box::{
    AgentCommand, BoxAct, Drag, Editing, FilesState, FoundFiles, Goes, Insert, KeptImage,
    MessageBox, SendMode, Waiting, WaitingMessage,
};
use crate::link::compose::new_task::NewTask;
use crate::link::compose::options::{
    AgentLook, AgentOption, Level, LevelGroup, Options, OtherAgent, Role, Worth,
};

pub fn all(config: &Config) -> Vec<String> {
    declared![
        config,
        BoxAct,
        SendMode,
        Goes,
        MessageBox,
        KeptImage,
        Insert,
        Waiting,
        WaitingMessage,
        Editing,
        AgentCommand,
        FilesState,
        FoundFiles,
        Drag,
        Worth,
        Role,
        Level,
        LevelGroup,
        AgentOption,
        AgentLook,
        OtherAgent,
        Options,
        NewTask
    ]
}
