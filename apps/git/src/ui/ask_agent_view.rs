use gpui::{
    AnyElement, ClickEvent, Context, Div, Hsla, Role, SharedString, Stateful, Window, div,
    prelude::*, px,
};
use ui_kit_gpui::dialog::{self, LIST_MAX_HEIGHT, popover_panel};
use ui_kit_gpui::theme::{self, palette, radius, space, text};
use ui_kit_gpui::widgets::{ROW_ACTION_HEIGHT, quiet_button, row_action};
use ui_kit_gpui::{elevation, focus, scrollbar, skeleton};

use super::ask_agent::AskAgent;
use super::dialogs::{Dialog, row};
use super::shell::Shell;
use crate::harness::{HarnessThread, ThreadState, ago};
use crate::recent;

const FIELD_EDGE: f32 = 1.0;
const LOADING_ROWS: usize = 3;
const LOADING_HEADER_WIDTH: f32 = 88.0;
const RING_REACH: f32 = focus::RING_OFFSET + focus::RING_WIDTH;
const RING_BELOW_ROW: f32 = RING_REACH - (space::CONTROL_HEIGHT - ROW_ACTION_HEIGHT) / 2.0;

fn detail(t: &HarnessThread, now: i64, sending: bool) -> String {
    let state = match t.state {
        _ if sending => Some("sending\u{2026}"),
        ThreadState::Running => Some("working"),
        ThreadState::Waiting => Some("waiting for you"),
        ThreadState::Idle => None,
    };
    let age = t.updated.map(|u| ago(u, now));
    state
        .into_iter()
        .map(String::from)
        .chain(age)
        .collect::<Vec<_>>()
        .join(" \u{00b7} ")
}

fn note(text: impl Into<SharedString>, color: Hsla) -> AnyElement {
    row()
        .px(px(space::ITEM_X))
        .text_color(color)
        .child(text.into())
        .into_any_element()
}

fn group_header(name: String, first: bool) -> AnyElement {
    div()
        .flex_none()
        .when(!first, |d| d.mt(px(space::ITEM_Y)))
        .px(px(space::ITEM_X))
        .text_size(px(text::SMALL))
        .line_height(px(text::LINE_SMALL))
        .font_weight(theme::MEDIUM)
        .text_color(palette().text_dim)
        .child(name)
        .into_any_element()
}

fn loading(now: f64, first: bool) -> AnyElement {
    let header = div()
        .flex()
        .flex_none()
        .items_center()
        .when(!first, |d| d.mt(px(space::ITEM_Y)))
        .h(px(text::LINE_SMALL))
        .px(px(space::ITEM_X))
        .child(skeleton::bar(px(LOADING_HEADER_WIDTH)));
    div()
        .id("agent-threads-loading")
        .flex()
        .flex_col()
        .opacity(skeleton::pulse(now))
        .aria_label("Looking for threads")
        .child(header)
        .children((0..LOADING_ROWS).map(skeleton::row))
        .into_any_element()
}

fn send_strip(send: Stateful<Div>, focused: bool) -> AnyElement {
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .right_0()
        .flex()
        .items_center()
        .pl(px(space::ITEM_X))
        .pr(px(space::ITEM_X))
        .rounded_r(px(radius::ROW))
        .bg(palette().control_hover)
        .when(!focused, |d| {
            d.opacity(0.0)
                .group_hover("agent-thread", |s| s.opacity(1.0))
        })
        .child(send)
        .into_any_element()
}

impl Shell {
    fn thread_row(
        &self,
        t: &HarnessThread,
        a: &AskAgent,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = palette();
        let now = recent::now() as i64;
        let thread = t.clone();
        let enabled = a.can_send(cx);
        let is_sending = a.sending.as_deref() == Some(t.id.as_str());
        let handle = a.send_focus.get(&t.id).map(|h| h.clone().tab_stop(enabled));
        let focused = !is_sending && handle.as_ref().is_some_and(|h| h.is_focused(window));
        let send = row_action(format!("agent-send-{}", t.id), "Send", enabled)
            .when_some(handle, |b, h| b.track_focus(&h))
            .when(enabled, |b| {
                b.on_click(cx.listener(move |shell, _: &ClickEvent, window, cx| {
                    shell.send_to_agent(thread.clone(), window, cx);
                }))
            });
        let send = if is_sending {
            send.into_any_element()
        } else {
            send_strip(send, focused)
        };
        let line = div()
            .id(format!("agent-thread-{}", t.id))
            .group("agent-thread")
            .relative()
            .flex()
            .flex_1()
            .min_w_0()
            .min_h(px(space::CONTROL_HEIGHT))
            .items_center()
            .gap(px(space::ITEM_X))
            .px(px(space::ITEM_X))
            .rounded(px(radius::ROW))
            .hover(|s| s.bg(p.control_hover))
            .when(focused, |d| d.bg(p.control_hover))
            .text_color(p.text_dim)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(p.text_strong)
                    .child(t.title.clone()),
            )
            .child(
                div()
                    .flex_none()
                    .text_size(px(text::SMALL))
                    .when(!is_sending, |d| {
                        d.group_hover("agent-thread", |s| s.invisible())
                    })
                    .when(focused, |d| d.invisible())
                    .child(detail(t, now, is_sending)),
            )
            .child(send);
        row().child(line)
    }

    fn thread_rows(
        &self,
        a: &AskAgent,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let p = palette();
        let several = a.lists.len() > 1;
        let mut rows = Vec::new();
        let mut first = true;
        for list in &a.lists {
            match &list.groups {
                None => {
                    window.request_animation_frame();
                    let now = a.opened.elapsed().as_secs_f64();
                    rows.push(loading(now, first));
                    first = false;
                }
                Some(Err(e)) => {
                    rows.push(note(format!("{}: {e}", list.harness), p.danger_text.into()))
                }
                Some(Ok(groups)) => {
                    for g in groups {
                        let name = if several {
                            format!("{} \u{00b7} {}", g.project, list.harness)
                        } else {
                            g.project.clone()
                        };
                        rows.push(group_header(name, first));
                        first = false;
                        for t in &g.threads {
                            rows.push(self.thread_row(t, a, window, cx).into_any_element());
                        }
                    }
                }
            }
        }
        if rows.is_empty() {
            rows.push(note("No open threads.", p.text_dim.into()));
        }
        rows
    }

    pub fn ask_agent_panel(&mut self, window: &Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let p = palette();
        let frame = popover_panel()
            .gap(px(space::ITEM_Y))
            .id("agent-dialog")
            .role(Role::Dialog)
            .aria_label("Cite");
        let Some(Dialog::Agent(a)) = &self.ops.dialog else {
            return frame;
        };
        let typing = a.comment.read(cx).is_focused(window);
        let field = div()
            .flex_none()
            .rounded(px(radius::FIELD))
            .border(px(FIELD_EDGE))
            .border_color(p.control_line)
            .when(typing, |d| {
                d.border_color(p.primary).shadow(elevation::focus_glow())
            })
            .bg(p.control)
            .px(px(space::ITEM_X - FIELD_EDGE))
            .py(px(space::ITEM_Y - FIELD_EDGE))
            .child(a.comment.clone());
        let error = a.error.clone().map(|e| {
            div()
                .flex_none()
                .px(px(space::ITEM_X))
                .text_color(p.danger_text)
                .child(e)
        });
        let scroll = &self.chrome.dialog.scroll;
        let scrolls = f32::from(scroll.max_offset().y) > 0.0;
        let rows = div()
            .flex()
            .flex_col()
            .pb(px(RING_BELOW_ROW.max(0.0)))
            .when(scrolls, |d| d.pr(px(scrollbar::HIT_WIDTH)))
            .children(self.thread_rows(a, window, cx));
        let threads = dialog::body("agent-threads", scroll, rows).max_h(px(LIST_MAX_HEIGHT));
        let copy = quiet_button("agent-copy", "Copy message", a.sending.is_none())
            .on_click(cx.listener(|shell, _, window, cx| shell.copy_for_agent(window, cx)));
        let copy = div().flex().flex_none().justify_end().child(copy);
        frame
            .child(field)
            .child(copy)
            .children(error)
            .child(threads)
    }
}
