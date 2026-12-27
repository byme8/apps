use std::cmp::Reverse;

use gpui::{
    AnyElement, Context, Div, FocusHandle, Rgba, Role, SharedString, Window, div, prelude::*, px,
};
use ui_kit_gpui::scrollbar::scroll_area;
use ui_kit_gpui::snapshot;
use ui_kit_gpui::theme::{palette, text};
use ui_kit_gpui::widgets::{labelled_as, tip_left};

use super::context::{grouped, line, short};
use super::view::{GLYPH, ROW_HEIGHT, bare_row, name, section};
use super::{Details, DetailsEvent};
use crate::thread::sub_agents::{SubAgent, SubAgentState, now};
use crate::ui::pressable::pressable;
use crate::ui::sign;

const MOST_ROWS: usize = 6;
const SHOWN_ROWS: f32 = 6.5;
const DURATION: f32 = 48.0;
const CONTEXT: f32 = 32.0;
const MINUTE: u64 = 60;
const HOUR: u64 = 60 * MINUTE;

fn word(state: SubAgentState) -> &'static str {
    match state {
        SubAgentState::Working => "working",
        SubAgentState::Done => "done",
        SubAgentState::Failed => "failed",
        SubAgentState::Stopped => "stopped",
    }
}

fn counts(agents: &[SubAgent]) -> String {
    let count = |state| {
        let of_state = agents.iter().filter(|agent| agent.state == state).count();
        (of_state > 0).then(|| format!("{of_state} {}", word(state)))
    };
    let ended = [
        SubAgentState::Done,
        SubAgentState::Failed,
        SubAgentState::Stopped,
    ];
    count(SubAgentState::Working).unwrap_or_else(|| {
        let ended: Vec<String> = ended.into_iter().filter_map(count).collect();
        ended.join(", ")
    })
}

pub(in crate::ui) fn context_told(context: u64) -> String {
    format!("Context: {} tokens", grouped(context))
}

pub(in crate::ui) fn duration(seconds: u64) -> String {
    match seconds {
        0..MINUTE => format!("{seconds}s"),
        MINUTE..HOUR => format!("{}m {:02}s", seconds / MINUTE, seconds % MINUTE),
        _ => format!("{}h {:02}m", seconds / HOUR, seconds % HOUR / MINUTE),
    }
}

fn counted(count: u64, unit: &str) -> String {
    let ending = if count == 1 { "" } else { "s" };
    format!("{count} {unit}{ending}")
}

fn spoken(seconds: u64) -> String {
    let minutes = seconds / MINUTE;
    match seconds {
        0..MINUTE => counted(seconds, "second"),
        MINUTE..HOUR => format!(
            "{} {}",
            counted(minutes, "minute"),
            counted(seconds % MINUTE, "second")
        ),
        _ => format!(
            "{} {}",
            counted(seconds / HOUR, "hour"),
            counted(minutes % MINUTE, "minute")
        ),
    }
}

pub(in crate::ui) fn state_sign(agent: &SubAgent, lasted: u64, ink: Rgba, window: &Window) -> Div {
    let p = palette();
    let ended = |mark, fill| sign::disc(mark, fill, ink).into_any_element();
    let shown = match agent.state {
        SubAgentState::Working => {
            sign::working(lasted as f64 / 1000.0, p.accent, window).into_any_element()
        }
        SubAgentState::Done => ended("✓", p.success),
        SubAgentState::Failed => ended("!", p.danger_text),
        SubAgentState::Stopped => ended("–", p.text_dim),
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(GLYPH))
        .child(shown)
}

fn number(width: f32, shown: String) -> Div {
    div()
        .flex()
        .flex_none()
        .justify_end()
        .w(px(width))
        .whitespace_nowrap()
        .child(shown)
}

fn row(
    agent: &SubAgent,
    now: u64,
    is_open: bool,
    focus: &FocusHandle,
    window: &Window,
    cx: &mut Context<Details>,
) -> AnyElement {
    let p = palette();
    let lasted = agent.lasted(now);
    let seconds = lasted / 1000;
    let context = agent.context.map(context_told);
    let told = [
        Some(agent.name.clone()),
        agent.kind.clone(),
        agent.doing.clone(),
        context.clone(),
    ];
    let told: Vec<String> = told.into_iter().flatten().collect();
    let label = [
        Some(agent.name.clone()),
        Some(word(agent.state).to_string()),
        Some(spoken(seconds)),
        context,
    ];
    let label: Vec<String> = label.into_iter().flatten().collect();
    let label = label.join(", ");
    let numbers = div()
        .flex()
        .flex_none()
        .gap(px(4.0))
        .text_size(px(text::SMALL))
        .text_color(p.text_dim)
        .child(number(DURATION, duration(seconds)))
        .child(number(
            CONTEXT,
            agent.context.map(short).unwrap_or_default(),
        ));
    let opens = format!("Open the sub-agent \u{201C}{}\u{201D}", agent.name);
    let id = agent.id.clone();
    let opening = pressable(bare_row().id("open").track_focus(focus), opens)
        .when(is_open, |row| row.bg(p.select))
        .when(!is_open, |row| row.hover(move |s| s.bg(p.raised_hover)))
        .child(state_sign(agent, lasted, p.popover, window))
        .child(name(agent.name.clone()))
        .child(numbers)
        .on_click(cx.listener(move |_, _, _, cx| cx.emit(DetailsEvent::SubAgent(id.clone()))));
    let row = div()
        .id(SharedString::from(agent.id.clone()))
        .flex_none()
        .relative()
        .children(snapshot::control("sub-agent", &label, true))
        .child(opening);
    labelled_as(tip_left(row, told.join("\n")), Role::ListItem, label).into_any_element()
}

fn heading(agents: &[SubAgent]) -> Div {
    let p = palette();
    line()
        .child(div().flex_1().text_color(p.text_dim).child("Sub-agents"))
        .child(div().flex_none().text_color(p.text).child(counts(agents)))
}

impl Details {
    pub(super) fn keep_rows(&mut self, cx: &mut Context<Self>) {
        let agents = &self.shown.sub_agents;
        self.rows
            .retain(|id, _| agents.iter().any(|agent| agent.id == *id));
        for agent in agents.iter() {
            self.rows
                .entry(agent.id.clone())
                .or_insert_with(|| cx.focus_handle().tab_index(0).tab_stop(true));
        }
    }

    fn reveal_focused(&mut self, order: &[&SubAgent], window: &Window) {
        let has_focus = |agent: &&SubAgent| {
            let focus = self.rows.get(&agent.id);
            focus.is_some_and(|focus| focus.is_focused(window))
        };
        let at = order.iter().position(has_focus);
        let focused = at.map(|at| order[at].id.clone());
        if let Some(at) = at.filter(|_| self.focused_row != focused) {
            self.scroll.scroll_to_item(at);
        }
        self.focused_row = focused;
    }

    pub(super) fn sub_agents_section(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let agents = self.shown.sub_agents.clone();
        if agents.is_empty() {
            return None;
        }
        let now = now();
        let (mut order, mut ended): (Vec<&SubAgent>, Vec<&SubAgent>) =
            agents.iter().partition(|agent| agent.is_working());
        ended.sort_by_key(|agent| Reverse(agent.ended));
        order.extend(ended);
        self.reveal_focused(&order, window);
        let open = self.shown.open_sub_agent.as_ref();
        let rows = order.into_iter().filter_map(|agent| {
            let focus = self.rows.get(&agent.id)?;
            let is_open = open == Some(&agent.id);
            Some(row(agent, now, is_open, focus, window, cx))
        });
        let rows = labelled_as(div().id("sub-agents"), Role::List, "Sub-agents")
            .flex()
            .flex_col()
            .children(rows);
        let scroll = &self.scroll;
        let list = if agents.len() > MOST_ROWS {
            let rows = rows.size_full().overflow_y_scroll().track_scroll(scroll);
            div()
                .flex()
                .h(px(ROW_HEIGHT * SHOWN_ROWS))
                .child(scroll_area("sub-agents-area", scroll.clone(), rows))
        } else {
            div().child(rows)
        };
        let section = section()
            .border_t_1()
            .border_color(palette().line)
            .child(heading(&agents))
            .child(list);
        Some(section)
    }
}
