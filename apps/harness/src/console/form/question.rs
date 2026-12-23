use gpui::{App, Context, Div, div, prelude::*, px};
use ui_kit_gpui::dialog::checkbox;
use ui_kit_gpui::theme::{palette, space};

use crate::console::Console;
use crate::console::parts::{Field, Look, area, line, named, press, text_of, wrapping_row};
use crate::server::event::{Question, QuestionChoice};
use crate::server::manual::Act;

const FIRST: [&str; 3] = [
    "Width",
    "What should happen to the rows when the window becomes narrower?",
    "Measure them again\nEstimate their height",
];
const NEXT: [&str; 3] = [
    "Tests",
    "Which tests should I write?",
    "Unit tests\nA test of the whole list\nNone",
];

struct Part {
    header: Field,
    text: Field,
    choices: Field,
    multiple: bool,
}

impl Part {
    fn new([header, text, choices]: [&'static str; 3], cx: &mut Context<Console>) -> Self {
        Self {
            header: line("Short name", header, cx),
            text: area("Question", text, cx),
            choices: area("Choices, one on each line", choices, cx),
            multiple: false,
        }
    }

    fn question(&self, cx: &App) -> Result<Question, String> {
        let text = text_of(&self.text, cx).trim().to_string();
        if text.is_empty() {
            return Err("Write the question first.".to_string());
        }
        let written = text_of(&self.choices, cx);
        let choices: Vec<QuestionChoice> = written
            .lines()
            .map(str::trim)
            .filter(|label| !label.is_empty())
            .map(|label| QuestionChoice {
                label: label.to_string(),
                description: String::new(),
                preview: None,
            })
            .collect();
        if choices.is_empty() {
            return Err("Write at least one choice first.".to_string());
        }
        Ok(Question {
            header: text_of(&self.header, cx).trim().to_string(),
            text,
            multiple: self.multiple,
            choices,
        })
    }
}

pub struct QuestionForm {
    parts: Vec<Part>,
}

impl QuestionForm {
    pub fn new(cx: &mut Context<Console>) -> Self {
        Self {
            parts: vec![Part::new(FIRST, cx)],
        }
    }

    pub fn first(&self) -> Option<&Field> {
        self.parts.first().map(|part| &part.text)
    }

    pub fn button(&self) -> &'static str {
        if self.parts.len() == 1 {
            "Ask question"
        } else {
            "Ask questions"
        }
    }

    pub fn act(&self, cx: &App) -> Result<Act, String> {
        let questions: Result<Vec<_>, _> =
            self.parts.iter().map(|part| part.question(cx)).collect();
        questions.map(|questions| Act::Question { questions })
    }

    fn part(&self, at: usize, part: &Part, cx: &Context<Console>) -> Div {
        let multiple = part.multiple;
        let toggle = checkbox(
            format!("multiple-{at}"),
            "Several may be picked",
            part.multiple,
        )
        .ml_0()
        .on_click(cx.listener(move |console, _, _, cx| {
            if let Some(part) = console.question_form().and_then(|f| f.parts.get_mut(at)) {
                part.multiple = !multiple;
            }
            cx.notify();
        }));
        let remove = (self.parts.len() > 1).then(|| {
            press(
                Look::Quiet,
                ("remove-question", at),
                "Remove question",
                None,
                cx,
                move |console, _, cx| {
                    if let Some(form) = console.question_form() {
                        form.parts.remove(at);
                    }
                    cx.notify();
                },
            )
        });
        div()
            .flex()
            .flex_col()
            .gap(px(space::ITEM_X))
            .when(at > 0, |d| {
                d.pt(px(space::ITEM_X))
                    .border_t_1()
                    .border_color(palette().line)
            })
            .child(named("Question", part.text.clone()))
            .child(named("Choices, one on each line", part.choices.clone()))
            .child(named("Short name", part.header.clone()))
            .child(
                wrapping_row()
                    .justify_between()
                    .child(toggle)
                    .children(remove),
            )
    }

    pub fn render(&self, cx: &Context<Console>) -> Div {
        let add = press(
            Look::Quiet,
            "add-question",
            "Add a question",
            None,
            cx,
            |console, _, cx| {
                let part = Part::new(NEXT, cx);
                if let Some(form) = console.question_form() {
                    form.parts.push(part);
                }
                cx.notify();
            },
        );
        let parts = self.parts.iter().enumerate();
        div()
            .flex()
            .flex_col()
            .gap(px(space::ITEM_X))
            .children(parts.map(|(at, part)| self.part(at, part, cx)))
            .child(div().flex().child(add))
    }
}
