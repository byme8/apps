use std::rc::Rc;

use gpui::{AnyElement, App, SharedString, Window, prelude::*};
use ui_kit_gpui::widgets::{Segment, segmented};

use super::diff_pane::FileDiffPane;

const SIDES_SHRINK: f32 = 100.0;

pub(super) type OnSide = Rc<dyn Fn(usize, &mut Window, &mut App)>;

#[derive(Clone)]
pub(super) struct SideToggle {
    pub labels: [String; 2],
    pub active: usize,
    pub on_select: OnSide,
}

#[derive(Clone)]
pub(super) struct Title {
    pub path: String,
    pub old_path: Option<String>,
    pub caption: Option<SharedString>,
    pub sides: Option<SideToggle>,
}

impl Title {
    pub fn new(path: String, old_path: Option<String>, caption: Option<SharedString>) -> Self {
        Self {
            path,
            old_path,
            caption,
            sides: None,
        }
    }
}

impl FileDiffPane {
    pub(super) fn sides(&self) -> Option<AnyElement> {
        let sides = self.title.as_ref()?.sides.clone()?;
        let on_select = sides.on_select.clone();
        let [a, b] = sides.labels;
        let items = [a, b].map(|label| Segment::new(label.clone()).tooltip(label));
        let toggle = segmented("conflict-sides", items, sides.active, move |i, w, cx| {
            on_select(i, w, cx)
        })
        .flex_shrink(SIDES_SHRINK)
        .min_w_0();
        Some(toggle.into_any_element())
    }
}
