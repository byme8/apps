use gpui::{AnyElement, Context, SharedString, div, prelude::*, px};
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::{button, labelled, primary_button};

use crate::server::event::ToolKind;
use crate::thread::permission::Asked;
use crate::thread::tool_call::ToolCall;
use crate::ui::shell::Shell;

pub fn question(tool: &ToolCall) -> &'static str {
    match tool.kind {
        ToolKind::Read => "Allow reading this?",
        ToolKind::Edit if tool.creates_file() => "Allow creating this file?",
        ToolKind::Edit => "Allow this change?",
        ToolKind::Delete => "Allow deleting this?",
        ToolKind::Move => "Allow moving this?",
        ToolKind::Search => "Allow this search?",
        ToolKind::Execute => "Allow running this command?",
        ToolKind::Fetch => "Allow fetching this?",
        ToolKind::SwitchMode => "Allow switching to another mode?",
        ToolKind::Think | ToolKind::Question | ToolKind::Other => "Allow this?",
    }
}

pub fn render(asked: &Asked, cx: &mut Context<Shell>) -> AnyElement {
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
            .on_click(cx.listener(move |shell, _, _, cx| shell.answer(request, &choice, cx)))
    });
    let choices: Vec<_> = choices.collect();
    div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_wrap()
        .gap(px(space::ITEM_X))
        .children(choices)
        .into_any_element()
}
