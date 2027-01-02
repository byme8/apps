mod row;
mod worker;

use std::sync::Arc;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::around::board::{Apparatus, BoardCard, BoardGoing, BoardLanes, Leading};
use super::around::cited::Citation;
use super::around::details::{Details, RunFoot};
use super::around::large::Large;
use super::around::side_panel::{SidePanel, whole};
use super::around::together::{Finding, Reach};
use super::beside::console::ConsoleChange;
use super::beside::devices::DeviceQuestion;
use super::beside::settings::Settings;
use super::beside::terminal::TerminalPanel;
use super::body::Body;
use super::compose::message_box::{AgentCommand, Drag, FoundFiles, MessageBox};
use super::compose::new_task::NewTask;
use super::compose::options::Options;
use super::limits::AllLimits;
use super::scope::Scope;
use super::standing::{Composed, Standing};
use super::threads::{Dialog, Folder, Head, ListEntry, Note, ThreadTitle};
pub use row::{
    Asks, Counts, Entry, Outcome, Receipt, Row, Run, Shape, Step, StepProgress, ToolKind, Voice,
};
pub use worker::{
    WorkerChanges, WorkerCommandEnd, WorkerFile, WorkerFileFate, WorkerItem, WorkerProgress,
    WorkerRun, WorkerState, WorkerStepEnd,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Change {
    Appearance {
        appearance: Appearance,
    },
    Sidebar {
        width: u32,
    },
    Folders {
        folders: Vec<Folder>,
    },
    List {
        is_listed: bool,
        items: Vec<ListEntry>,
    },
    ListItem {
        entry: ListEntry,
    },
    ListOrder {
        keys: Vec<String>,
    },
    Titles {
        titles: Vec<ThreadTitle>,
    },
    Note {
        note: Option<Note>,
    },
    Dialog {
        dialog: Option<Dialog>,
    },
    Device {
        question: Option<DeviceQuestion>,
    },
    Finding {
        finding: Finding,
    },
    Reach {
        reach: Option<Reach>,
    },
    Apparatus {
        apparatus: Apparatus,
    },
    Board {
        cards: Vec<BoardCard>,
    },
    BoardLanes {
        lanes: BoardLanes,
    },
    BoardHere {
        card: Option<BoardCard>,
    },
    BoardGoing {
        going: BoardGoing,
    },
    Leading {
        leading: Option<Leading>,
    },
    Limits {
        limits: AllLimits,
    },
    Large {
        large: Option<Large>,
    },
    SidePanel {
        panel: Option<SidePanel>,
        width: Option<u32>,
    },
    SidePanelText {
        #[serde(serialize_with = "whole")]
        #[ts(type = "string | null")]
        text: Option<Arc<String>>,
    },
    Details {
        is_hidden: bool,
        details: Option<Details>,
    },
    Run {
        foot: Option<RunFoot>,
    },
    Citations {
        citations: Vec<Citation>,
    },
    MessageBox {
        message_box: MessageBox,
    },
    Options {
        options: Option<Options>,
    },
    Commands {
        commands: Vec<AgentCommand>,
    },
    FoundFiles {
        found: Option<FoundFiles>,
    },
    Drag {
        drag: Option<Drag>,
    },
    NewTask {
        task: Box<Option<NewTask>>,
    },
    Terminal {
        panel: Option<TerminalPanel>,
        height: Option<u32>,
    },
    Head {
        head: Option<Head>,
    },
    Standing {
        standing: Standing,
    },
    Composed {
        composed: Composed,
    },
    Picture {
        scope: Option<Scope>,
        entries: Vec<Entry>,
    },
    Entry {
        entry: Entry,
    },
    Grew {
        key: u64,
        text: String,
    },
    Order {
        keys: Vec<u64>,
    },
    Shape {
        shape: Shape,
    },
    Body {
        key: u64,
        body: Body,
    },
    Flush {
        number: u32,
    },
    Settings {
        settings: Settings,
    },
    Console {
        change: ConsoleChange,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Batch {
    pub number: u32,
    pub whole: bool,
    pub changes: Vec<Change>,
}
