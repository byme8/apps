use ts_rs::{Config, TS};

use super::declared;
use crate::link::beside::console::{
    AskedQuestion, ConsoleAct, ConsoleChange, ConsoleState, Ending, Filled, FormField, Kind,
    KindForm, LogCitation, LogEntry, OpenAsk, PlannedStep, RunningTool, ScenarioRow, Whys,
};
use crate::server::manual::{Control, Finish, Group, Speed};

pub fn all(config: &Config) -> Vec<String> {
    declared![
        config,
        ConsoleAct,
        Ending,
        Kind,
        AskedQuestion,
        PlannedStep,
        Filled,
        FormField,
        KindForm,
        ScenarioRow,
        Whys,
        RunningTool,
        OpenAsk,
        ConsoleState,
        LogCitation,
        LogEntry,
        ConsoleChange,
        Speed,
        Control,
        Finish,
        Group
    ]
}
