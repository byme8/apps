use gpui::{
    AnyElement, Context, Div, Entity, Role, SharedString, Stateful, Subscription, div, prelude::*,
    px,
};
use ui_kit_gpui::dialog::{SelectRadio, checkbox, on_select, radio, radio_group};
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};
use ui_kit_gpui::theme::{self, palette, radius, space, text};
use ui_kit_gpui::widgets::{button, labelled, labelled_as, primary_button};

use super::output::mono;
use crate::server::event::{Question, QuestionChoice};
use crate::thread::question::{Asking, Pick, Picked};
use crate::ui::shell::Shell;

const UNDER_LABEL: f32 = 22.0;
const MAX_LINES: usize = 8;

pub struct QuestionCard {
    request: u64,
    fields: Vec<Entity<TextField>>,
    _edits: Vec<Subscription>,
}

struct Place<'a> {
    request: u64,
    at: usize,
    question: &'a Question,
    picked: &'a Picked,
}

impl QuestionCard {
    pub fn new(asking: &Asking, cx: &mut Context<Shell>) -> Self {
        let request = asking.id;
        let (fields, edits) = asking
            .each()
            .enumerate()
            .map(|(at, (question, picked))| {
                let field = cx.new(|cx| {
                    TextField::new(cx)
                        .multiline(1, MAX_LINES)
                        .submit_on_enter()
                        .with_text(picked.typed().to_string())
                        .with_label(format!("Your own answer to: {}", question.text))
                        .with_placeholder("Type your own answer")
                });
                let edits = cx.subscribe(&field, move |shell, field, event, cx| match event {
                    TextFieldEvent::Changed => {
                        let typed = field.read(cx).text().to_string();
                        shell.type_other(request, at, &typed, cx);
                    }
                    TextFieldEvent::Submit => shell.reply(request, cx),
                    TextFieldEvent::Cancel => {}
                });
                (field, edits)
            })
            .unzip();
        Self {
            request,
            fields,
            _edits: edits,
        }
    }

    pub fn request(&self) -> u64 {
        self.request
    }

    pub fn render(&self, asking: &Asking, cx: &mut Context<Shell>) -> AnyElement {
        let request = self.request;
        let questions: Vec<AnyElement> = asking
            .each()
            .zip(&self.fields)
            .enumerate()
            .map(|(at, ((question, picked), field))| {
                let place = Place {
                    request,
                    at,
                    question,
                    picked,
                };
                place.render(field, cx)
            })
            .collect();
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(space::DIALOG_PAD))
            .children(questions)
            .child(actions(request, asking.answers().is_some(), cx))
            .into_any_element()
    }
}

impl Place<'_> {
    fn id(&self, part: &str) -> SharedString {
        format!("question-{}-{}-{part}", self.request, self.at).into()
    }

    fn render(&self, field: &Entity<TextField>, cx: &mut Context<Shell>) -> AnyElement {
        let p = palette();
        let name = self.question.text.clone();
        let group = if self.question.multiple {
            labelled_as(div().id(self.id("choices")), Role::Group, name)
        } else {
            radio_group(self.id("choices"), name)
        };
        let choices: Vec<AnyElement> = self
            .question
            .choices
            .iter()
            .enumerate()
            .map(|(at, choice)| self.choice(at, choice, cx))
            .collect();
        let header = div()
            .text_size(px(text::SMALL))
            .line_height(px(text::LINE_SMALL))
            .text_color(p.text_dim)
            .child(self.question.header.clone());
        let asked = div()
            .w_full()
            .font_weight(theme::STRONG)
            .text_color(p.text_strong)
            .child(self.question.text.clone());
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(space::ITEM_Y))
            .when(!self.question.header.trim().is_empty(), |d| d.child(header))
            .child(asked)
            .child(
                group
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(space::ITEM_Y))
                    .children(choices)
                    .child(div().flex().child(self.control(Pick::Other, "Other", cx))),
            )
            .child(div().w_full().pl(px(UNDER_LABEL)).child(field.clone()))
            .into_any_element()
    }

    fn control(&self, pick: Pick, label: &str, cx: &mut Context<Shell>) -> Stateful<Div> {
        let (request, at) = (self.request, self.at);
        let on = self.picked.has(pick);
        let id = match pick {
            Pick::Choice(choice) => self.id(&choice.to_string()),
            Pick::Other => self.id("other"),
        };
        let label = label.to_string();
        if self.question.multiple {
            checkbox(id, label, on)
                .on_click(cx.listener(move |shell, _, _, cx| shell.pick(request, at, pick, cx)))
        } else {
            on_select(
                radio(id, label, on),
                cx.listener(move |shell, _: &SelectRadio, _, cx| {
                    shell.pick(request, at, pick, cx);
                }),
            )
        }
    }

    fn choice(&self, at: usize, choice: &QuestionChoice, cx: &mut Context<Shell>) -> AnyElement {
        let pick = Pick::Choice(at);
        let described = !choice.description.trim().is_empty();
        let preview = choice.preview.as_ref().filter(|_| self.picked.has(pick));
        let control = self.control(pick, &choice.label, cx);
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .child(div().flex().child(control))
            .when(described, |d| {
                d.child(
                    div()
                        .w_full()
                        .pl(px(UNDER_LABEL))
                        .text_color(palette().text_dim)
                        .child(choice.description.clone()),
                )
            })
            .children(preview.map(|preview| {
                div()
                    .w_full()
                    .min_w_0()
                    .pl(px(UNDER_LABEL))
                    .pt(px(space::ITEM_Y))
                    .child(
                        div()
                            .id(self.id(&format!("preview-{at}")))
                            .w_full()
                            .flex()
                            .overflow_x_scroll()
                            .restrict_scroll_to_axis()
                            .px(px(space::INSET_PAD))
                            .py(px(space::INSET_PAD_Y))
                            .rounded(px(radius::ROW))
                            .bg(palette().raised)
                            .child(
                                mono(preview.clone(), cx)
                                    .w_auto()
                                    .flex_none()
                                    .whitespace_nowrap(),
                            ),
                    )
            }))
            .into_any_element()
    }
}

fn actions(request: u64, ready: bool, cx: &mut Context<Shell>) -> AnyElement {
    let submit = primary_button(
        SharedString::from(format!("question-{request}-submit")),
        "Submit",
        palette().primary,
        ready,
    );
    let decline = button(
        SharedString::from(format!("question-{request}-decline")),
        "Decline",
        true,
    );
    div()
        .w_full()
        .flex()
        .flex_wrap()
        .gap(px(space::ITEM_X))
        .child(labelled(submit, "Submit").when(ready, |b| {
            b.on_click(cx.listener(move |shell, _, _, cx| shell.reply(request, cx)))
        }))
        .child(
            labelled(decline, "Decline")
                .on_click(cx.listener(move |shell, _, _, cx| shell.decline(request, cx))),
        )
        .into_any_element()
}
