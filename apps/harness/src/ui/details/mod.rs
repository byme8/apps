mod context;
mod group_notes;
pub mod place;
mod settled;
mod started_by;
mod sub_agents;
mod view;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use gpui::{
    App, Context, EventEmitter, FocusHandle, KeyBinding, ScrollHandle, Task, actions, prelude::*,
};

use crate::repository::{self, Repository};
use crate::server::event::Usage;
use crate::store::record::GroupId;
use crate::thread::ThreadId;
use crate::thread::sub_agents::SubAgent;
pub use group_notes::OfGroup;
pub use started_by::StartedBy;
pub(in crate::ui) use {context::short, sub_agents::context_told};
pub(in crate::ui) use {sub_agents::duration, sub_agents::state_sign};

actions!(harness, [ToggleDetails]);

pub const TOGGLE_TIP: &str = if cfg!(target_os = "macos") {
    "Thread details (Cmd+Shift+B)"
} else {
    "Thread details (Ctrl+Shift+B)"
};

pub fn bind_keys(cx: &mut App) {
    let keys = if cfg!(target_os = "macos") {
        "cmd-shift-b"
    } else {
        "ctrl-shift-b"
    };
    cx.bind_keys([KeyBinding::new(keys, ToggleDetails, None)]);
}

pub enum DetailsEvent {
    Open(ThreadId),
    Notes(GroupId),
    BringBack,
    SubAgent(String),
}

impl EventEmitter<DetailsEvent> for Details {}

#[derive(Default)]
pub struct Shown {
    pub folder: PathBuf,
    pub usage: Option<Usage>,
    pub started_by: Option<StartedBy>,
    pub is_settled: bool,
    pub group: Option<OfGroup>,
    pub sub_agents: Arc<[SubAgent]>,
    pub open_sub_agent: Option<String>,
}

#[derive(Default)]
pub struct Details {
    shown: Shown,
    scroll: ScrollHandle,
    rows: HashMap<String, FocusHandle>,
    focused_row: Option<String>,
    repository: Option<Repository>,
    is_fresh: bool,
    reading: Option<Task<()>>,
}

impl Details {
    pub fn show(&mut self, shown: Shown, is_open: bool, cx: &mut Context<Self>) {
        if self.shown.folder != shown.folder {
            self.repository = None;
            self.is_fresh = false;
            self.reading = None;
        }
        self.shown = shown;
        self.keep_rows(cx);
        if is_open && !self.is_fresh {
            self.is_fresh = true;
            self.read(cx);
        }
        cx.notify();
    }

    pub fn expire(&mut self) {
        self.is_fresh = false;
    }

    #[cfg(test)]
    pub fn usage(&self) -> Option<Usage> {
        self.shown.usage
    }

    #[cfg(test)]
    pub fn is_reading(&self) -> bool {
        self.reading.is_some()
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let folder = self.shown.folder.clone();
        self.reading = Some(cx.spawn(async move |details, cx| {
            let read = cx.background_spawn(async move { repository::read(&folder) });
            let repository = read.await;
            let _ = details.update(cx, |details, cx| {
                details.repository = repository;
                details.reading = None;
                cx.notify();
            });
        }));
    }
}
