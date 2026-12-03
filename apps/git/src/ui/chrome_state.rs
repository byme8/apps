use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use gpui::{Bounds, Context, FocusHandle, Pixels, Window, canvas, prelude::*};
use ui_kit_gpui::selection::Glide;

use super::dialogs::DialogChrome;
use super::ops_ui::Ops;
use super::picker::Picker;
use super::shell::Shell;

#[derive(Clone, Default)]
pub struct Anchor(Rc<Cell<Option<Bounds<Pixels>>>>);

impl Anchor {
    pub fn get(&self) -> Option<Bounds<Pixels>> {
        self.0.get()
    }

    pub fn probe(&self) -> impl IntoElement + use<> {
        let cell = self.0.clone();
        canvas(move |bounds, _, _| cell.set(Some(bounds)), |_, _, _, _| {})
            .absolute()
            .size_full()
    }
}

#[derive(Default)]
pub struct Chrome {
    pub dialog: DialogChrome,
    pub picker: Option<Picker>,
    pub pull_anchor: Anchor,
    pub pull_caret: Option<FocusHandle>,
    pub branch_actions_anchor: Anchor,
    pub log_glide: Glide,
    pub files_glide: Glide,
}

impl Chrome {
    pub fn forget_anchors(&self) {
        self.pull_anchor.0.set(None);
        self.branch_actions_anchor.0.set(None);
    }
}

impl Shell {
    pub fn return_focus(
        &mut self,
        opener: Option<FocusHandle>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match opener.filter(|h| h.is_rendered(window)) {
            Some(h) => window.focus(&h, cx),
            None => window.focus(&self.focus, cx),
        }
    }
}

impl Default for Ops {
    fn default() -> Self {
        Ops {
            running: None,
            current: None,
            started: Instant::now(),
            note: None,
            results: 0,
            dialog: None,
        }
    }
}
