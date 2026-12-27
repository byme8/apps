use gpui::{AnyElement, App, Context, Entity, Role, div, prelude::*, px};
use ui_kit_gpui::icons;
use ui_kit_gpui::markdown_select::MarkdownText;
use ui_kit_gpui::theme::{self, palette, space, text};
use ui_kit_gpui::widgets::{card, labelled_as};

use crate::server::event::{PlanStep, StepProgress};
use crate::ui::pane::Pane;
use crate::ui::selectable::selectable;

const CIRCLE: char = '\u{E18A}';
const MARK_SIZE: f32 = 14.0;

pub struct PlanCard {
    texts: Vec<Entity<MarkdownText>>,
}

impl PlanCard {
    pub fn new(steps: &[PlanStep], cx: &mut Context<Pane>) -> Self {
        let mut card = Self { texts: Vec::new() };
        card.refresh(steps, cx);
        card
    }

    pub fn refresh(&mut self, steps: &[PlanStep], cx: &mut Context<Pane>) {
        self.texts.truncate(steps.len());
        for (text, step) in self.texts.iter().zip(steps) {
            text.update(cx, |text, cx| text.set_plain(step.text.clone(), cx));
        }
        for step in &steps[self.texts.len()..] {
            self.texts.push(selectable("Step", &step.text, cx));
        }
    }

    pub fn texts(&self) -> impl Iterator<Item = &Entity<MarkdownText>> {
        self.texts.iter()
    }

    pub fn render(&self, at: usize, steps: &[PlanStep], cx: &App) -> AnyElement {
        render(at, steps, &self.texts, cx)
    }
}

fn render(at: usize, steps: &[PlanStep], texts: &[Entity<MarkdownText>], cx: &App) -> AnyElement {
    let p = palette();
    let done = steps
        .iter()
        .filter(|step| step.progress == StepProgress::Completed)
        .count();
    let heading = div()
        .flex()
        .items_center()
        .gap(px(space::ITEM_X))
        .child(
            div()
                .text_size(px(text::READING))
                .font_weight(theme::MEDIUM)
                .text_color(p.text_strong)
                .child("Plan"),
        )
        .child(
            div()
                .text_size(px(text::SMALL))
                .text_color(p.text_dim)
                .child(format!("{done} of {} done", steps.len())),
        );
    let step = |(i, step): (usize, &PlanStep)| {
        let (mark, state, color) = match step.progress {
            StepProgress::Pending => (
                icons::glyph(CIRCLE, MARK_SIZE, p.icon_dim, cx).into_any_element(),
                "not started",
                p.text,
            ),
            StepProgress::InProgress => (
                icons::chevron(p.accent).into_any_element(),
                "in progress",
                p.text_strong,
            ),
            StepProgress::Completed => (
                icons::check(p.success).into_any_element(),
                "done",
                p.text_dim,
            ),
        };
        let row = div()
            .id(("plan-step", i))
            .w_full()
            .flex()
            .gap(px(space::ITEM_X))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .w(px(icons::ICON_BOX))
                    .h(px(text::LINE_BODY))
                    .child(mark),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_color(color)
                    .children(texts.get(i).cloned()),
            );
        labelled_as(row, Role::ListItem, format!("{}, {state}", step.text))
    };
    card()
        .id(("plan", at))
        .w_full()
        .px(px(space::CARD_PAD))
        .py(px(space::INSET_PAD))
        .gap(px(space::ITEM_Y))
        .text_size(px(text::BODY))
        .line_height(px(text::LINE_BODY))
        .child(heading)
        .children(steps.iter().enumerate().map(step))
        .into_any_element()
}
