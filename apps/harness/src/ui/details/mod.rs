pub mod place;
mod view;

use std::path::PathBuf;

use gpui::{App, Context, KeyBinding, Task, actions, prelude::*};

use crate::repository::{self, Repository};
use crate::server::event::Usage;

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

#[derive(Default)]
pub struct Details {
    folder: PathBuf,
    usage: Option<Usage>,
    repository: Option<Repository>,
    is_fresh: bool,
    reading: Option<Task<()>>,
}

impl Details {
    pub fn show(
        &mut self,
        folder: PathBuf,
        usage: Option<Usage>,
        is_open: bool,
        cx: &mut Context<Self>,
    ) {
        if self.folder != folder {
            self.folder = folder;
            self.repository = None;
            self.is_fresh = false;
            self.reading = None;
        }
        self.usage = usage;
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
        self.usage
    }

    #[cfg(test)]
    pub fn is_reading(&self) -> bool {
        self.reading.is_some()
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let folder = self.folder.clone();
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
