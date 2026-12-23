use std::collections::HashMap;

use gpui::{Context, Div, div, prelude::*, px};
use ui_kit_gpui::settings_page::card;
use ui_kit_gpui::theme::space;

use super::Console;
use super::parts::{Field, Look, area, heading, named, press, small, strong, text_of};
use crate::server::manual::{Act, Finish, OpenRequest, OpenTool};

#[derive(Default)]
pub struct Outputs {
    fields: HashMap<String, Field>,
}

impl Outputs {
    pub fn follow(&mut self, tools: &[OpenTool], cx: &mut Context<Console>) {
        self.fields
            .retain(|id, _| tools.iter().any(|tool| tool.id == *id));
        for tool in tools {
            self.fields
                .entry(tool.id.clone())
                .or_insert_with(|| area("Output", tool.output.clone(), cx));
        }
    }
}

fn entry(title: &str) -> Div {
    card()
        .p(px(space::INSET_PAD))
        .gap(px(space::ITEM_X))
        .child(strong(title.to_string()))
}

fn actions() -> Div {
    div().flex().justify_end().gap(px(space::ITEM_X))
}

impl Console {
    fn finish(&mut self, id: String, outcome: Finish, cx: &mut Context<Self>) {
        let output = self.desk().outputs.fields.get(&id);
        let output = output.map_or_else(String::new, |field| text_of(field, cx));
        let done = Act::ToolDone {
            id,
            outcome,
            output,
        };
        self.act(done, cx);
    }

    fn open_tool(&self, at: usize, tool: &OpenTool, cx: &Context<Self>) -> Div {
        let why = self.why_not_act();
        let (failed, done) = (tool.id.clone(), tool.id.clone());
        let field = self.desk().outputs.fields.get(&tool.id).cloned();
        entry(&tool.title)
            .children(field.map(|field| named("Output", field)))
            .child(
                actions()
                    .child(press(
                        Look::Plain,
                        ("tool-failed", at),
                        "Failed",
                        why,
                        cx,
                        move |console, _, cx| console.finish(failed.clone(), Finish::Failed, cx),
                    ))
                    .child(press(
                        Look::Primary,
                        ("tool-done", at),
                        "Done",
                        why,
                        cx,
                        move |console, _, cx| console.finish(done.clone(), Finish::Completed, cx),
                    )),
            )
    }

    fn open_request(&self, at: usize, request: &OpenRequest, cx: &Context<Self>) -> Div {
        let id = request.id.clone();
        entry(&request.title)
            .child(small(format!("Harness was asked: {}", request.asked)))
            .child(actions().child(press(
                Look::Plain,
                ("take-back", at),
                "Take back",
                self.why_blocked(),
                cx,
                move |console, _, cx| console.act(Act::Withdraw { id: id.clone() }, cx),
            )))
    }

    pub fn running_section(&self, cx: &Context<Self>) -> Option<Div> {
        let state = &self.desk().state;
        let (requests, tools) = (&state.requests, &state.tools);
        if requests.is_empty() && tools.is_empty() {
            return None;
        }
        let requests = requests.iter().enumerate();
        let tools = tools.iter().enumerate();
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(space::ITEM_X))
                .child(heading("Running"))
                .children(requests.map(|(at, request)| self.open_request(at, request, cx)))
                .children(tools.map(|(at, tool)| self.open_tool(at, tool, cx))),
        )
    }
}
