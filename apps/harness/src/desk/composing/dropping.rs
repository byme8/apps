use std::path::PathBuf;

use crate::desk::note::Moved;
use crate::desk::windows::Window;
use crate::desk::{Desk, WindowName};
use crate::link::compose::message_box::Drag;
use crate::thread::ThreadId;

pub struct Dragged {
    drag: Drag,
    files: Vec<PathBuf>,
}

impl Desk {
    pub(in crate::desk) fn dragged(&mut self, name: WindowName, moved: Moved) {
        let number = self.count();
        let Some(window) = self.window_mut(name) else {
            return;
        };
        let held = &mut window.composing.dragged;
        let is_dropped = held.as_ref().is_some_and(|held| held.drag.is_dropped);
        let brings_files = !matches!(moved, Moved::Left | Moved::Over { files: None, .. });
        if is_dropped && !brings_files {
            return;
        }
        let before = held.take().filter(|_| !is_dropped);
        let of_before = before.as_ref().map(|held| held.drag.number);
        let (files, x, y, is_dropped) = match moved {
            Moved::Left => return,
            Moved::Over { files, x, y } => match files.or(before.map(|held| held.files)) {
                Some(files) => (files, x, y, false),
                None => return,
            },
            Moved::Dropped { files, x, y } => (files, x, y, true),
        };
        *held = Some(Dragged {
            drag: Drag {
                number: of_before.unwrap_or(number),
                x,
                y,
                is_dropped,
            },
            files,
        });
    }

    pub(super) fn take_drop(&mut self, name: WindowName, thread: ThreadId, number: u32) {
        let Some(window) = self.window_mut(name) else {
            return;
        };
        let is_it = |held: &mut Dragged| held.drag.number == number && held.drag.is_dropped;
        if let Some(Dragged { files, .. }) = window.composing.dragged.take_if(is_it) {
            self.attach(thread, files);
        }
    }

    pub(super) fn drag_in(&self, window: &Window) -> Option<Drag> {
        let dragged = window.composing.dragged.as_ref();
        dragged.map(|dragged| dragged.drag.clone())
    }
}
