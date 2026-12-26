use std::path::PathBuf;

use gpui::{AnyElement, App, Context, Div, Window, div, prelude::*, px};
use ui_kit_gpui::theme::space;

use super::tool_body::{Home, ToolBody};
use super::tool_row;
use crate::thread::ThreadId;
use crate::thread::requests::Requested;
use crate::thread::tool_call::ToolCall;
use crate::ui::pane::Pane;

const INSET_LEFT: f32 = 6.0;
const INSET_RIGHT: f32 = 2.0;
const BELOW: f32 = 16.0;
const RUN_INDENT: f32 = 16.0;

pub fn in_run(row: impl IntoElement) -> AnyElement {
    div()
        .w_full()
        .min_w_0()
        .pl(px(RUN_INDENT))
        .child(row)
        .into_any_element()
}

pub struct ToolCard {
    body: ToolBody,
    open: bool,
}

pub struct Scene<'a> {
    pub at: usize,
    pub folders: &'a [PathBuf],
    pub asked: Requested<'a>,
    pub in_turn: bool,
    pub now: f64,
    pub link: Option<ThreadId>,
}

impl ToolCard {
    pub fn new(tool: &ToolCall, cx: &mut Context<Pane>) -> Self {
        Self {
            body: ToolBody::new(Home::Conversation, tool, cx),
            open: false,
        }
    }

    pub fn refresh(&mut self, tool: &ToolCall, cx: &mut Context<Pane>) {
        self.body.refresh(tool, cx);
    }

    pub fn selected_text(&self, cx: &App) -> Option<String> {
        self.body.selected_text(cx)
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn toggle(&mut self) {
        self.open = !self.open;
    }

    pub fn render(
        &self,
        tool: &ToolCall,
        scene: &Scene,
        window: &mut Window,
        cx: &mut Context<Pane>,
    ) -> AnyElement {
        let is_open = self.open && scene.link.is_none();
        let row = tool_row::render(tool, scene, is_open, self.body.counts(), window, cx);
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .child(row)
            .when(is_open, |d| d.child(self.details(tool, scene.at, cx)))
            .into_any_element()
    }

    fn details(&self, tool: &ToolCall, at: usize, cx: &mut Context<Pane>) -> Div {
        let shown = self.body.details(tool, &format!("tool-{at}"), cx);
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .pl(px(INSET_LEFT))
            .pr(px(INSET_RIGHT))
            .pb(px(BELOW))
            .gap(px(space::INSET_PAD_Y))
            .children(shown)
    }
}
