use gpui::{Context, Div, SharedString, Stateful, div, prelude::*, px};
use ui_kit_gpui::theme::{palette, text};
use ui_kit_gpui::widgets::{button, labelled, primary_button};

use crate::server::event::ToolKind;
use crate::thread::permission::Asked;
use crate::thread::tool_call::ToolCall;
use crate::ui::cards::tool_body::ToolBody;
use crate::ui::pane::Pane;

const PART_GAP: f32 = 10.0;
const QUESTION_LINE: f32 = 20.0;

pub fn question(tool: &ToolCall) -> &'static str {
    match tool.kind {
        ToolKind::Read => "Allow reading this?",
        ToolKind::Edit if tool.creates_file() => "Allow creating this file?",
        ToolKind::Edit => "Allow this change?",
        ToolKind::Delete => "Allow deleting this?",
        ToolKind::Move => "Allow moving this?",
        ToolKind::Search | ToolKind::LookUp => "Allow this search?",
        ToolKind::Execute => "Allow running this command?",
        ToolKind::Fetch => "Allow fetching this?",
        ToolKind::SwitchMode => "Allow switching to another mode?",
        ToolKind::Think | ToolKind::Question | ToolKind::Thread | ToolKind::Other => "Allow this?",
    }
}

pub fn body(
    request: u64,
    parts: &ToolBody,
    tool: &ToolCall,
    cx: &mut Context<Pane>,
) -> Stateful<Div> {
    let p = palette();
    let id = format!("request-{request}");
    let says_more = !tool.title.trim().is_empty() && tool.command() != Some(tool.title.as_str());
    let details = parts.details(tool, &id, cx);
    let details = details
        .into_iter()
        .map(|part| div().flex_none().w_full().min_w_0().child(part));
    div()
        .id(SharedString::from(id))
        .gap(px(PART_GAP))
        .text_size(px(text::BODY))
        .line_height(px(text::LINE_BODY))
        .text_color(p.text)
        .child(
            div()
                .flex_none()
                .w_full()
                .text_size(px(text::READING))
                .line_height(px(QUESTION_LINE))
                .child(question(tool)),
        )
        .when(says_more, |d| {
            d.child(div().flex_none().w_full().child(tool.title.clone()))
        })
        .children(details)
}

pub fn actions(asked: &Asked, cx: &mut Context<Pane>) -> Div {
    let p = palette();
    let request = asked.id;
    let main = asked.choices.iter().position(|choice| choice.allows);
    let choices = asked.choices.iter().enumerate().map(|(i, choice)| {
        let id = SharedString::from(format!("answer-{request}-{i}"));
        let name = choice.name.clone();
        let pressed = if main == Some(i) {
            primary_button(id, name.clone(), p.primary, true)
        } else {
            button(id, name.clone(), true)
        };
        let choice = choice.id.clone();
        labelled(pressed, name)
            .max_w_full()
            .text_size(px(text::READING))
            .on_click(cx.listener(move |pane, _, _, cx| pane.answer(request, &choice, cx)))
    });
    let choices: Vec<_> = choices.collect();
    div().children(choices)
}
