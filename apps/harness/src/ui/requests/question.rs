use gpui::{Context, Entity, Subscription, Window, prelude::*};
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};

use super::asked::{Ask, Open};
use crate::server::event::Question;
use crate::thread::question::{Asking, Pick, Picked};
use crate::ui::pane::Pane;

const MAX_LINES: usize = 8;
const PLACEHOLDER: &str = "Type your own answer, or leave this blank to use the selected option";

pub struct Questions {
    pub at: usize,
    fields: Vec<Entity<TextField>>,
    _edits: Vec<Subscription>,
}

impl Questions {
    pub fn new(asking: &Asking, window: &Window, cx: &mut Context<Pane>) -> Self {
        let request = asking.id;
        let (fields, edits) = asking
            .each()
            .enumerate()
            .map(|(at, (question, picked))| {
                let field = cx.new(|cx| {
                    TextField::new(cx)
                        .multiline(1, MAX_LINES)
                        .submit_on_enter()
                        .bare()
                        .reading()
                        .with_text(picked.typed().to_string())
                        .with_label(format!("Your own answer to: {}", question.text))
                        .with_placeholder(PLACEHOLDER)
                });
                let edits =
                    cx.subscribe_in(&field, window, move |pane, field, event, window, cx| {
                        match event {
                            TextFieldEvent::Changed => {
                                let typed = field.read(cx).text().to_string();
                                pane.type_other(request, at, &typed, cx);
                            }
                            TextFieldEvent::Submit => pane.next_question(window, cx),
                            TextFieldEvent::Cancel => {}
                        }
                    });
                (field, edits)
            })
            .unzip();
        Self {
            at: 0,
            fields,
            _edits: edits,
        }
    }

    pub fn field(&self) -> Option<&Entity<TextField>> {
        self.fields.get(self.at)
    }
}

pub struct Step<'a> {
    pub question: &'a Question,
    pub picked: &'a Picked,
    pub is_last: bool,
    pub is_ready: bool,
}

impl<'a> Open<'a> {
    pub fn step(&self, at: usize) -> Option<Step<'a>> {
        let Ask::Questions(asking) = self.ask else {
            return None;
        };
        let (question, picked) = asking.each().nth(at)?;
        let is_last = at + 1 == asking.questions.len();
        let is_ready = if is_last {
            asking.answers().is_some()
        } else if picked.has(Pick::Other) {
            !picked.typed().trim().is_empty()
        } else {
            (0..question.choices.len()).any(|choice| picked.has(Pick::Choice(choice)))
        };
        Some(Step {
            question,
            picked,
            is_last,
            is_ready,
        })
    }
}
