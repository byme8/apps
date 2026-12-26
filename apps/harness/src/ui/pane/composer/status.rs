use gpui::{AnyElement, Context, Rgba, div, prelude::*, px};
use ui_kit_gpui::theme::{palette, radius, space, text};
use ui_kit_gpui::{glyph, icons};

use super::surface::FIELD_PAD_X;
use crate::thread::Thread;
use crate::thread::state::State;
use crate::ui::pane::Pane;
use crate::ui::pressable::pressable;

fn waiting(thread: &Thread) -> Option<(char, Rgba, String)> {
    let p = palette();
    let agent = thread.agent();
    if !thread.permissions().is_empty() {
        Some((
            glyph::SHIELD,
            p.modified,
            format!("{agent} is waiting for your permission"),
        ))
    } else if !thread.questions().is_empty() {
        Some((
            glyph::QUESTION,
            p.asking,
            format!("{agent} has a question for you"),
        ))
    } else {
        None
    }
}

fn state(thread: &Thread) -> Option<String> {
    let agent = thread.agent();
    Some(match thread.state() {
        State::Idle if thread.is_held() => format!("Preparing the conversation for {agent}"),
        State::Idle if thread.works_behind() => format!("{agent} is working in the background"),
        State::Loading => format!("Starting {agent}"),
        State::Working | State::Waiting => format!("{agent} is working"),
        State::Closed | State::Idle => return None,
        State::Failed(_) => "Press Retry to go on.".to_string(),
    })
}

pub fn render(thread: &Thread, cx: &mut Context<Pane>) -> AnyElement {
    let p = palette();
    let line = div()
        .text_size(px(text::SMALL))
        .line_height(px(text::LINE_SMALL))
        .text_color(p.text_dim);
    let shown = if let Some((mark, color, waiting)) = waiting(thread) {
        let link = line
            .id("waiting")
            .flex()
            .items_center()
            .gap(px(space::ITEM_Y))
            .rounded(px(radius::MARK))
            .text_color(color)
            .hover(move |s| s.bg(p.control_hover))
            .child(icons::glyph(mark, text::BODY, color, cx))
            .child(waiting.clone());
        let link = pressable(link, waiting)
            .on_click(cx.listener(|pane, _, _, cx| pane.reveal_request(cx)));
        div().flex().child(link)
    } else {
        match thread.options().problem() {
            Some(problem) => line.text_color(p.danger_text).child(problem.to_string()),
            None => match state(thread) {
                Some(said) => line.child(said),
                None => return div().into_any_element(),
            },
        }
    };
    div()
        .flex_none()
        .w_full()
        .pt(px(space::ITEM_Y))
        .px(px(FIELD_PAD_X))
        .child(shown)
        .into_any_element()
}
