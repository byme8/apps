mod asking;
pub mod notes;
mod topics;
mod working;

use gpui::{AnyElement, App, Context, SharedString, div, prelude::*, px};
use ui_kit_gpui::theme::{palette, radius, space, text};

use super::Pane;
use crate::thread::topics::Told;
use crate::ui::cards::tool_row::{HEIGHT, INSET, shown_chevron};
use crate::ui::pressable::pressable;
use topics::OpenTopic;

const TOPIC_GAP: f32 = 8.0;
const BELOW: f32 = 16.0;
const TEXT_INSET: f32 = 4.0;
const WRITER: &str = "The compacted texts were written by a small model.";

pub struct ContextNote {
    text: SharedString,
    topics: Vec<OpenTopic>,
    is_open: bool,
}

fn head(
    at: usize,
    shown: &SharedString,
    is_open: bool,
    cx: &mut Context<Pane>,
) -> impl IntoElement + use<> {
    let head = div()
        .id(("context-note", at))
        .min_w_0()
        .m(px(INSET))
        .min_h(px(HEIGHT))
        .flex()
        .items_center()
        .gap(px(space::ITEM_Y))
        .rounded(px(radius::ROW))
        .text_size(px(text::SMALL))
        .line_height(px(text::LINE_SMALL))
        .text_color(palette().text_dim)
        .child(div().min_w_0().child(shown.clone()))
        .child(shown_chevron(is_open, cx));
    pressable(head, shown.clone())
        .border_2()
        .aria_expanded(is_open)
        .on_click(cx.listener(move |pane, _, _, cx| pane.toggle_card(at, cx)))
}

impl ContextNote {
    pub fn new(text: &str, told: &[Told], cx: &mut Context<Pane>) -> Self {
        Self {
            text: text.to_string().into(),
            topics: told.iter().map(|told| OpenTopic::new(told, cx)).collect(),
            is_open: false,
        }
    }

    pub fn is_open(&self) -> bool {
        self.is_open
    }

    pub fn toggle(&mut self) {
        self.is_open = !self.is_open;
    }

    pub fn selected_text(&self, cx: &App) -> Option<String> {
        self.topics.iter().find_map(|topic| topic.selected_text(cx))
    }

    pub fn render(&self, at: usize, cx: &mut Context<Pane>) -> AnyElement {
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .child(head(at, &self.text, self.is_open, cx))
            .when(self.is_open, |note| note.child(self.opened()))
            .into_any_element()
    }

    fn opened(&self) -> impl IntoElement + use<> {
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(TOPIC_GAP))
            .px(px(TEXT_INSET))
            .pt(px(TOPIC_GAP))
            .pb(px(BELOW))
            .children(self.topics.iter().map(OpenTopic::render))
            .child(topics::small(WRITER))
    }
}
