use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use gpui::{Bounds, Context, Div, FocusHandle, Pixels, Window, canvas, div, prelude::*, px};
use ui_kit_gpui::chrome::TITLE_HEIGHT;
use ui_kit_gpui::selection::Glide;
use ui_kit_gpui::theme::space;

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
    pub picker_anchor: Anchor,
    pub switch_anchor: Anchor,
    pub sidebar: super::sidebar::Sidebar,
    pub pull_all_anchor: Anchor,
    pub log_glide: Glide,
    pub files_glide: Glide,
    pub search: super::search_everywhere::SearchState,
}

impl Chrome {
    pub fn forget_anchors(&self) {
        self.pull_anchor.0.set(None);
        self.branch_actions_anchor.0.set(None);
    }
}

pub fn popup_frame(anchor: &Anchor, width: f32, window: &Window) -> Div {
    let viewport = f32::from(window.viewport_size().width);
    let bounds = anchor.get();
    let top = bounds.map_or(TITLE_HEIGHT, |b| f32::from(b.bottom()));
    let wanted = bounds.map_or(space::WINDOW_MARGIN, |b| f32::from(b.left()));
    let left = wanted
        .min(viewport - width - space::WINDOW_MARGIN)
        .max(space::WINDOW_MARGIN);
    div()
        .absolute()
        .top(px(top))
        .bottom(px(space::WINDOW_MARGIN))
        .left(px(left))
        .flex()
        .flex_col()
        .items_start()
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
