use gpui::{ClickEvent, Context, Div, Role, SharedString, Stateful, div, prelude::*, px};
use ui_kit_gpui::dialog::{SelectRadio, checkbox, radio, radio_group};
use ui_kit_gpui::theme::{self, palette, radius, space, text};
use ui_kit_gpui::widgets::{keycap, labelled_as};

use super::question::Step;
use crate::server::event::QuestionChoice;
use crate::thread::question::Pick;
use crate::ui::cards::output::mono;
use crate::ui::pane::Pane;

const MARK_GAP: f32 = 10.0;
const UNDER_LABEL: f32 = 26.0;
const LABEL_LINE: f32 = 18.0;
const ABOUT_TEXT: f32 = 11.0;
const ABOUT_GAP: f32 = 2.0;
const QUESTION_ALPHA: f32 = 0.85;
const LABEL_ALPHA: f32 = 0.7;
const HOVER_ALPHA: f32 = 0.01;
const DIGITS: usize = 9;
const WHILE_TYPING: &str = if cfg!(target_os = "macos") {
    "\u{2325}"
} else {
    "Alt+"
};

fn id(request: u64, at: usize, part: &str) -> SharedString {
    format!("question-{request}-{at}-{part}").into()
}

fn key(choice: usize, is_typing: bool) -> String {
    let digit = choice + 1;
    if is_typing {
        format!("{WHILE_TYPING}{digit}")
    } else {
        digit.to_string()
    }
}

pub fn body(
    request: u64,
    at: usize,
    step: &Step,
    is_typing: bool,
    cx: &mut Context<Pane>,
) -> Stateful<Div> {
    let name = step.question.text.clone();
    let group = id(request, at, "choices");
    let group = if step.question.multiple {
        labelled_as(div().id(group), Role::Group, name.clone())
    } else {
        radio_group(group, name.clone())
    };
    let offered = step.question.choices.iter().enumerate();
    let choices: Vec<Stateful<Div>> = offered
        .map(|(choice, offered)| {
            let part = id(request, at, &choice.to_string());
            let key = (choice < DIGITS).then(|| key(choice, is_typing));
            row(part, choice, offered, step, cx).children(key.map(keycap))
        })
        .collect();
    group
        .child(
            div()
                .flex_none()
                .w_full()
                .pb(px(space::ITEM_Y))
                .text_size(px(text::READING))
                .line_height(px(text::LINE_READING))
                .text_color(theme::tint(palette().text, QUESTION_ALPHA))
                .child(name),
        )
        .children(choices)
}

fn control(
    id: SharedString,
    choice: usize,
    label: &str,
    step: &Step,
    cx: &mut Context<Pane>,
) -> Stateful<Div> {
    let on = step.picked.has(Pick::Choice(choice));
    let label = label.to_string();
    let control = if step.question.multiple {
        checkbox(id, label, on)
    } else {
        radio(id, label, on).on_action(cx.listener(move |pane, _: &SelectRadio, window, cx| {
            pane.choose(choice, false, window, cx);
        }))
    };
    let p = palette();
    let ink = if on {
        p.text
    } else {
        theme::tint(p.text, LABEL_ALPHA)
    };
    control
        .min_w_0()
        .py_0()
        .text_color(ink)
        .gap(px(MARK_GAP))
        .text_size(px(text::READING))
        .line_height(px(LABEL_LINE))
        .font_weight(theme::MEDIUM)
        .on_click(cx.listener(move |pane, event: &ClickEvent, window, cx| {
            if matches!(event, ClickEvent::Keyboard(_)) {
                pane.choose(choice, true, window, cx);
            }
        }))
}

fn preview(id: SharedString, shown: String, cx: &Context<Pane>) -> Div {
    div()
        .w_full()
        .min_w_0()
        .pl(px(UNDER_LABEL))
        .pt(px(space::ITEM_Y))
        .child(
            div()
                .id(id)
                .w_full()
                .flex()
                .overflow_x_scroll()
                .restrict_scroll_to_axis()
                .px(px(space::INSET_PAD))
                .py(px(space::INSET_PAD_Y))
                .rounded(px(radius::ROW))
                .bg(palette().raised)
                .child(mono(shown, cx).w_auto().flex_none().whitespace_nowrap()),
        )
}

fn row(
    id: SharedString,
    choice: usize,
    offered: &QuestionChoice,
    step: &Step,
    cx: &mut Context<Pane>,
) -> Stateful<Div> {
    let p = palette();
    let described = !offered.description.trim().is_empty();
    let control = control(id.clone(), choice, &offered.label, step, cx);
    let shown = offered.preview.clone();
    let shown = shown.map(|shown| preview(format!("{id}-preview").into(), shown, cx));
    let about = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(ABOUT_GAP))
        .child(div().flex().child(control))
        .when(described, |d| {
            d.child(
                div()
                    .w_full()
                    .pl(px(UNDER_LABEL))
                    .text_size(px(ABOUT_TEXT))
                    .line_height(px(text::LINE_SMALL))
                    .text_color(p.text_dim)
                    .child(offered.description.clone()),
            )
        })
        .children(shown);
    div()
        .id(SharedString::from(format!("{id}-row")))
        .flex_none()
        .mx(px(-space::ROW_INSET_X))
        .py(px(space::ROW_INSET_X))
        .pl(px(space::ROW_INSET_X))
        .flex()
        .items_start()
        .gap(px(MARK_GAP))
        .rounded(px(radius::ROW))
        .cursor_pointer()
        .hover(move |s| s.bg(theme::tint(p.text, HOVER_ALPHA)))
        .on_click(cx.listener(move |pane, _, window, cx| pane.choose(choice, true, window, cx)))
        .child(about)
}
