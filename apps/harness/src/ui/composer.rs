use gpui::{AnyElement, App, Context, Entity, FocusHandle, Focusable, div, prelude::*, px};
use ui_kit_gpui::markdown_view::READING_WIDTH;
use ui_kit_gpui::text_field::TextField;
use ui_kit_gpui::theme::{palette, radius, space, text};
use ui_kit_gpui::widgets::{button, labelled, primary_button};
use ui_kit_gpui::{glyph, icons};

use super::cards::tool_glyph;
use super::pressable::pressable;
use super::shell::Shell;
use crate::thread::Thread;
use crate::thread::state::State;

const MAX_LINES: usize = 8;

fn placeholder(agent: &str) -> String {
    format!("Message {agent}")
}

pub struct Composer {
    field: Entity<TextField>,
}

impl Composer {
    pub fn new(agent: &str, cx: &mut Context<Shell>) -> Self {
        let field = cx.new(|cx| {
            TextField::new(cx)
                .multiline(1, MAX_LINES)
                .submit_on_enter()
                .with_label("Message")
                .with_placeholder(placeholder(agent))
        });
        Self { field }
    }

    pub fn address(&self, agent: &str, cx: &mut App) {
        self.field.update(cx, |field, cx| {
            field.set_placeholder(placeholder(agent), cx)
        });
    }

    pub fn field(&self) -> &Entity<TextField> {
        &self.field
    }

    pub fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.field.focus_handle(cx)
    }

    pub fn text(&self, cx: &App) -> String {
        self.field.read(cx).text().to_string()
    }

    pub fn clear(&self, cx: &mut App) {
        self.field.update(cx, |field, cx| field.set_text("", cx));
    }

    pub fn give_back(&self, refused: String, cx: &mut App) {
        self.field.update(cx, |field, cx| {
            let text = if field.text().trim().is_empty() {
                refused
            } else {
                format!("{refused}\n{}", field.text())
            };
            field.set_text(text, cx);
        });
    }

    fn status(&self, thread: &Thread, agent: &str, cx: &mut Context<Shell>) -> AnyElement {
        let p = palette();
        let line = div()
            .text_size(px(text::SMALL))
            .line_height(px(text::LINE_SMALL))
            .text_color(p.text_dim);
        let request = if !thread.permissions().is_empty() {
            let waiting = format!("{agent} is waiting for your permission");
            Some((glyph::SHIELD, waiting))
        } else if !thread.questions().is_empty() {
            Some((
                tool_glyph::QUESTION,
                format!("{agent} has a question for you"),
            ))
        } else {
            None
        };
        if let Some((mark, waiting)) = request {
            let link = line
                .id("waiting")
                .flex()
                .items_center()
                .gap(px(space::ITEM_Y))
                .rounded(px(radius::MARK))
                .text_color(p.text_strong)
                .hover(move |s| s.bg(p.control_hover))
                .child(icons::glyph(mark, text::BODY, p.text_strong, cx))
                .child(waiting.clone());
            let link = pressable(link, waiting)
                .on_click(cx.listener(|shell, _, _, cx| shell.reveal_request(cx)));
            return div().flex().child(link).into_any_element();
        }
        if let Some(problem) = thread.options().problem() {
            return line
                .text_color(p.danger_text)
                .child(problem.to_string())
                .into_any_element();
        }
        let status = match thread.state() {
            State::Starting => format!("Starting {agent}"),
            State::Working | State::Waiting => format!("{agent} is working"),
            State::Idle => "Enter sends, Shift+Enter starts a new line".to_string(),
            State::Failed(_) => "Press Retry to go on.".to_string(),
        };
        line.child(status).into_any_element()
    }

    pub fn render(
        &self,
        thread: &Thread,
        agent: &str,
        citations: Option<AnyElement>,
        options: Option<AnyElement>,
        cx: &mut Context<Shell>,
    ) -> AnyElement {
        let p = palette();
        let blank = citations.is_none() && self.field.read(cx).text().trim().is_empty();
        let action = if thread.in_turn() {
            labelled(button("stop", "Stop", true), "Stop")
                .on_click(cx.listener(|shell, _, _, cx| shell.stop(cx)))
        } else {
            let ready = *thread.state() == State::Idle && !blank;
            labelled(primary_button("send", "Send", p.primary, ready), "Send").when(ready, |b| {
                b.on_click(cx.listener(|shell, _, _, cx| shell.send(cx)))
            })
        };
        let row = div()
            .w_full()
            .flex()
            .items_end()
            .gap(px(space::ITEM_X))
            .child(div().flex_1().min_w_0().child(self.field.clone()))
            .child(div().flex_none().child(action));
        div()
            .flex()
            .flex_none()
            .w_full()
            .justify_center()
            .border_t_1()
            .border_color(p.line)
            .bg(p.panel)
            .child(
                div()
                    .w_full()
                    .max_w(px(READING_WIDTH))
                    .px(px(space::DIALOG_PAD))
                    .py(px(space::INSET_PAD))
                    .flex()
                    .flex_col()
                    .gap(px(space::ITEM_Y))
                    .children(citations)
                    .child(row)
                    .children(options)
                    .child(self.status(thread, agent, cx)),
            )
            .into_any_element()
    }
}
