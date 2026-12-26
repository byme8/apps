use gpui::{Context, Div, Role, Window, div, prelude::*, px};
use ui_kit_gpui::theme::{self, palette, space, text};
use ui_kit_gpui::widgets::{icon_button, labelled, labelled_as, tip};
use ui_kit_gpui::{glyph, snapshot};

use crate::thread::sub_agents::{SubAgent, SubAgentState, now};
use crate::ui::details::{context_told, duration, short, state_sign};
use crate::ui::pane::Pane;

const HEIGHT: f32 = 48.0;
const BACK: &str = "Back to the thread";
const BACK_TIP: &str = "Back to the thread (Escape)";
const BETWEEN: &str = " · ";

fn word(state: SubAgentState) -> &'static str {
    match state {
        SubAgentState::Working => "Working",
        SubAgentState::Done => "Done",
        SubAgentState::Failed => "Failed",
        SubAgentState::Stopped => "Stopped",
    }
}

fn about(agent: &SubAgent, lasted: u64) -> String {
    let context = agent.context;
    let parts = [
        Some(word(agent.state).to_string()),
        Some(duration(lasted / 1000)),
        context.map(|context| format!("{} tokens", short(context))),
        agent.kind.clone(),
    ];
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    parts.join(BETWEEN)
}

pub(super) fn render(agent: &SubAgent, window: &Window, cx: &mut Context<Pane>) -> Div {
    let p = palette();
    let lasted = agent.lasted(now());
    let back = icon_button("sub-agent-back", glyph::CARET_LEFT, None, true);
    let back = labelled(back, BACK)
        .flex_none()
        .hoverable_tooltip(tip(BACK_TIP))
        .on_click(cx.listener(|pane, _, window, cx| pane.back_to_thread(None, window, cx)));
    let name = labelled_as(
        div().id("sub-agent-name"),
        Role::Heading,
        agent.name.clone(),
    )
    .relative()
    .truncate()
    .text_size(px(text::READING))
    .line_height(px(text::LINE_CONTROL))
    .font_weight(theme::MEDIUM)
    .text_color(p.text)
    .hoverable_tooltip(tip(agent.name.clone()))
    .children(snapshot::control("open sub-agent", &agent.name, true))
    .child(agent.name.clone());
    let about = div()
        .id("sub-agent-about")
        .truncate()
        .text_size(px(text::SMALL))
        .line_height(px(text::LINE_SMALL))
        .text_color(p.text_dim)
        .when_some(agent.context, |line, context| {
            line.hoverable_tooltip(tip(context_told(context)))
        })
        .child(about(agent, lasted));
    div()
        .flex()
        .flex_none()
        .items_center()
        .w_full()
        .h(px(HEIGHT))
        .gap(px(space::ITEM_X))
        .pl(px(space::INSET_PAD))
        .pr(px(space::GUTTER))
        .border_b_1()
        .border_color(p.line)
        .child(back)
        .child(state_sign(agent, lasted, p.canvas, window))
        .child(div().flex_1().min_w_0().child(name).child(about))
}
