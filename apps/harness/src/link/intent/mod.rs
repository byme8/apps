mod folders;
mod kinds;
mod typed;

use serde::Deserialize;
use ts_rs::TS;

use super::around::cited::Citing;
use super::around::side_panel::SidePanelAct;
use super::around::together::{GroupStep, NotesStep, Place};
use super::beside::{
    console::ConsoleAct, devices::DeviceAnswer, settings::SettingsAct, terminal::TerminalAct,
};
use super::compose::message_box::BoxAct;
use super::scope::Scope;
pub use folders::{AtFolder, FolderAct};
pub use kinds::Stage;
pub use typed::{Choice, Decision, Measured, PickedAnswer, Typed, TypedAnswer, Walk};

#[derive(Clone, Debug, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Intent {
    Send(Typed),
    Typed(Typed),
    Flushed {
        number: u32,
        typed: Option<Typed>,
    },
    Stop {
        thread: u64,
    },
    Retry {
        thread: u64,
    },
    PageMeasured(Measured),
    OpenLink {
        url: String,
    },
    Again,

    Unfold {
        scope: Scope,
        entry: u64,
    },
    Fold {
        scope: Scope,
        entry: u64,
    },
    Answer {
        thread: u64,
        request: u64,
        choice: String,
    },
    Pick(PickedAnswer),
    TypeOther(TypedAnswer),
    Reply {
        thread: u64,
        request: u64,
    },
    Decline {
        thread: u64,
        request: u64,
    },

    New {
        folder: Option<String>,
    },
    AddFolder,
    Folder(AtFolder),
    Open {
        thread: u64,
    },
    Walk {
        to: Walk,
    },
    Toggle {
        section: String,
    },
    Filter {
        folders: Vec<String>,
    },
    Rename {
        thread: u64,
    },
    Remove {
        thread: u64,
    },
    CopySession {
        thread: u64,
    },
    Name {
        dialog: u32,
        text: String,
    },
    Decide {
        dialog: u32,
        choice: Decision,
    },
    Drawn {
        dialog: u32,
    },
    HideNote,
    SidebarWidth {
        width: u32,
    },
    Paste,
    Quit,

    Compose {
        thread: u64,
        act: BoxAct,
    },

    OpenPage {
        thread: u64,
        entry: u64,
    },
    OpenFile {
        thread: u64,
        path: String,
    },
    CloseLarge {
        number: u32,
    },
    ReloadLarge {
        number: u32,
    },
    OpenSiteOutside {
        number: u32,
    },

    FoldThread {
        thread: u64,
        is_folded: bool,
    },
    Move {
        thread: u64,
        place: Place,
    },
    AskParent {
        thread: u64,
    },
    Choose {
        dialog: u32,
        parent: u64,
    },
    Weigh {
        thread: Option<u64>,
    },
    NewUnder {
        thread: u64,
    },
    NewIn {
        group: u64,
    },
    NewGroup {
        with: Option<u64>,
    },
    RenameGroup {
        group: u64,
    },
    MoveGroup {
        group: u64,
        step: GroupStep,
    },
    DeleteGroup {
        group: u64,
    },
    Settle {
        thread: u64,
    },
    BringBack {
        thread: u64,
    },
    ShowSettled {
        is_shown: bool,
    },
    Search {
        text: String,
    },
    OpenNotes {
        group: u64,
    },
    Notes {
        dialog: u32,
        step: NotesStep,
    },

    Show {
        scope: Scope,
    },
    SidePanel {
        thread: u64,
        act: SidePanelAct,
    },
    SidePanelWidth {
        width: u32,
    },
    KeepDetails {
        is_shown: bool,
    },
    WatchDetails {
        is_seen: bool,
    },
    OpenFolder {
        thread: u64,
    },
    OpenChanges {
        thread: u64,
    },
    StopWork {
        thread: u64,
        work: String,
    },
    Board(super::around::board::AtBoard),
    Cite(Citing),
    Fork(Citing),
    Comment {
        thread: u64,
        citation: u64,
        text: String,
    },
    Uncite {
        thread: u64,
        citation: u64,
    },

    Terminal {
        thread: u64,
        act: TerminalAct,
    },
    TerminalHeight {
        height: u32,
    },
    CopyText {
        text: String,
    },
    Settings {
        act: SettingsAct,
    },
    OpenSettings,
    Device(DeviceAnswer),
    CheckLimits {
        is_asked: bool,
    },
    CloseWindow,

    Console {
        act: ConsoleAct,
    },
}
