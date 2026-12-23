mod plan;
mod question;
mod tool;

use gpui::{App, Context, Div, Focusable, Window, div, prelude::*, px};
use ui_kit_gpui::settings_page::card;
use ui_kit_gpui::theme::space;

use super::Console;
use super::kinds::Kind;
use super::parts::{Field, Look, area, named, press, problem, strong, text_of};
use crate::server::manual::Act;
use plan::PlanForm;
use question::QuestionForm;
use tool::ToolForm;

const THOUGHT: &str = "The heights are measured once. When the width changes, they are too old.";

enum Body {
    Think(Field),
    Tool(ToolForm),
    Question(QuestionForm),
    Plan(PlanForm),
}

pub struct Form {
    pub kind: Kind,
    body: Body,
    problem: Option<String>,
}

impl Form {
    fn new(kind: Kind, cx: &mut Context<Console>) -> Self {
        let body = match kind {
            Kind::Think => Body::Think(area("Thought", THOUGHT, cx)),
            Kind::Question => Body::Question(QuestionForm::new(cx)),
            Kind::Plan => Body::Plan(PlanForm::new(cx)),
            Kind::Read
            | Kind::Edit
            | Kind::Create
            | Kind::Command
            | Kind::Search
            | Kind::Fetch
            | Kind::Other => Body::Tool(ToolForm::new(kind, cx)),
        };
        Self {
            kind,
            body,
            problem: None,
        }
    }

    fn first(&self) -> Option<&Field> {
        match &self.body {
            Body::Think(field) => Some(field),
            Body::Tool(form) => form.first(),
            Body::Question(form) => form.first(),
            Body::Plan(form) => form.first(),
        }
    }

    fn button(&self) -> &'static str {
        match &self.body {
            Body::Think(_) => "Show thought",
            Body::Tool(form) => form.button(),
            Body::Question(form) => form.button(),
            Body::Plan(_) => "Show plan",
        }
    }

    fn act(&self, cx: &App) -> Result<Act, String> {
        match &self.body {
            Body::Think(field) => {
                let text = text_of(field, cx);
                if text.trim().is_empty() {
                    return Err("Write the thought first.".to_string());
                }
                Ok(Act::Think { text })
            }
            Body::Tool(form) => form.act(cx),
            Body::Question(form) => form.act(cx),
            Body::Plan(form) => form.act(cx),
        }
    }
}

impl Console {
    pub fn toggle_form(&mut self, kind: Kind, window: &mut Window, cx: &mut Context<Self>) {
        let open = self.desk().form.as_ref();
        let was_open = open.is_some_and(|form| form.kind == kind);
        self.desk_mut().form = (!was_open).then(|| Form::new(kind, cx));
        if let Some(field) = self.desk().form.as_ref().and_then(Form::first) {
            window.focus(&field.focus_handle(cx), cx);
            self.show_form();
        }
        cx.notify();
    }

    fn open_body(&mut self) -> Option<&mut Body> {
        self.desk_mut().form.as_mut().map(|form| &mut form.body)
    }

    fn tool_form(&mut self) -> Option<&mut ToolForm> {
        match self.open_body() {
            Some(Body::Tool(form)) => Some(form),
            _ => None,
        }
    }

    fn question_form(&mut self) -> Option<&mut QuestionForm> {
        match self.open_body() {
            Some(Body::Question(form)) => Some(form),
            _ => None,
        }
    }

    fn plan_form(&mut self) -> Option<&mut PlanForm> {
        match self.open_body() {
            Some(Body::Plan(form)) => Some(form),
            _ => None,
        }
    }

    fn use_form(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(form) = &mut self.desk_mut().form else {
            return;
        };
        match form.act(cx) {
            Ok(act) => {
                self.desk_mut().form = None;
                self.act(act, cx);
                self.reply.focus(window, cx);
            }
            Err(problem) => form.problem = Some(problem),
        }
        cx.notify();
    }

    pub fn open_form(&self, cx: &Context<Self>) -> Option<Div> {
        let form = self.desk().form.as_ref()?;
        let body = match &form.body {
            Body::Think(field) => named("Thought", field.clone()),
            Body::Tool(form) => form.render(cx),
            Body::Question(form) => form.render(cx),
            Body::Plan(form) => form.render(cx),
        };
        let why = self.why_not_act();
        let close = press(
            Look::Plain,
            "close-form",
            "Close",
            None,
            cx,
            |console, _, cx| {
                console.desk_mut().form = None;
                cx.notify();
            },
        );
        let go = press(
            Look::Primary,
            "use-form",
            form.button(),
            why,
            cx,
            Self::use_form,
        );
        let actions = div()
            .flex()
            .justify_end()
            .gap(px(space::ITEM_X))
            .child(close)
            .child(go);
        Some(
            card()
                .p(px(space::INSET_PAD))
                .gap(px(space::ITEM_X))
                .child(strong(form.kind.label()))
                .child(body)
                .children(form.problem.clone().map(problem))
                .child(actions),
        )
    }
}
