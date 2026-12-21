use std::path::PathBuf;

use gpui::{AnyElement, App, Context, Div, SharedString, Window, div, prelude::*, px};
use ui_kit_gpui::theme::{self, palette, space};
use ui_kit_gpui::widgets::card;

use super::diff_pane::DiffPane;
use super::output::{TextPane, block, mono};
use super::question_card::QuestionCard;
use super::{permission_card, tool_row};
use crate::server::event::ToolContent;
use crate::thread::requests::Requested;
use crate::thread::tool_call::ToolCall;
use crate::ui::shell::Shell;

enum Pane {
    Diff(DiffPane),
    Text(TextPane),
    Other(String),
}

pub struct ToolCard {
    content: Vec<ToolContent>,
    panes: Vec<Pane>,
    questions: Vec<QuestionCard>,
    chosen: Option<bool>,
    asking: bool,
}

pub struct Scene<'a> {
    pub at: usize,
    pub folders: &'a [PathBuf],
    pub asked: Requested<'a>,
    pub in_turn: bool,
    pub now: f64,
}

impl ToolCard {
    pub fn new(tool: &ToolCall, asked: &Requested, cx: &mut Context<Shell>) -> Self {
        let mut card = Self {
            content: Vec::new(),
            panes: Vec::new(),
            questions: Vec::new(),
            chosen: None,
            asking: false,
        };
        card.refresh(tool, asked, cx);
        card
    }

    pub fn refresh(&mut self, tool: &ToolCall, asked: &Requested, cx: &mut Context<Shell>) {
        let asking = !asked.is_empty();
        if asking && !self.asking && self.chosen == Some(false) {
            self.chosen = None;
        }
        self.asking = asking;
        let mut old = std::mem::take(&mut self.questions);
        for question in &asked.questions {
            let kept = old.iter().position(|card| card.request() == question.id);
            self.questions.push(match kept {
                Some(at) => old.swap_remove(at),
                None => QuestionCard::new(question, cx),
            });
        }
        if self.content == tool.content {
            return;
        }
        let mut old = std::mem::take(&mut self.panes);
        self.panes = tool
            .content
            .iter()
            .map(|content| match content {
                ToolContent::Text(text) => {
                    let kept = old.iter().position(|pane| matches!(pane, Pane::Text(_)));
                    let pane = match kept.map(|at| old.remove(at)) {
                        Some(Pane::Text(pane)) => pane,
                        _ => TextPane::new(cx),
                    };
                    pane.show(text, cx);
                    Pane::Text(pane)
                }
                ToolContent::Other(kind) => Pane::Other(kind.clone()),
                ToolContent::Diff(diff) => {
                    let kept = old
                        .iter()
                        .position(|pane| matches!(pane, Pane::Diff(shown) if shown.shows(diff)));
                    kept.map_or_else(|| Pane::Diff(DiffPane::new(diff, cx)), |at| old.remove(at))
                }
            })
            .collect();
        self.content.clone_from(&tool.content);
    }

    pub fn selected_text(&self, cx: &App) -> Option<String> {
        self.panes.iter().find_map(|pane| match pane {
            Pane::Text(text) => text.selected_text(cx),
            Pane::Diff(_) | Pane::Other(_) => None,
        })
    }

    pub fn is_open(&self) -> bool {
        self.chosen.unwrap_or(self.asking)
    }

    pub fn toggle(&mut self) {
        self.chosen = Some(!self.is_open());
    }

    pub fn show_request(&mut self) {
        if !self.is_open() {
            self.chosen = None;
        }
    }

    pub fn render(
        &self,
        tool: &ToolCall,
        scene: &Scene,
        window: &mut Window,
        cx: &mut Context<Shell>,
    ) -> AnyElement {
        let open = self.is_open();
        let row = tool_row::render(tool, scene, open, self.counts(), window, cx);
        card()
            .w_full()
            .min_w_0()
            .child(row)
            .when(open, |d| d.child(self.body(tool, scene, cx)))
            .into_any_element()
    }

    fn counts(&self) -> Option<(u32, u32)> {
        let diffs = self.panes.iter().filter_map(|pane| match pane {
            Pane::Diff(diff) => diff.counts(),
            Pane::Text(_) | Pane::Other(_) => None,
        });
        diffs.reduce(|(a, r), (added, removed)| (a + added, r + removed))
    }

    fn body(&self, tool: &ToolCall, scene: &Scene, cx: &mut Context<Shell>) -> Div {
        let shown = if scene.asked.questions.is_empty() {
            self.details(tool, scene, cx)
        } else {
            let questions = self.questions.iter().zip(&scene.asked.questions);
            questions
                .map(|(card, asking)| card.render(asking, cx))
                .collect()
        };
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(space::INSET_PAD_Y))
            .px(px(space::INSET_PAD))
            .pt(px(space::ITEM_Y))
            .pb(px(space::INSET_PAD))
            .children(shown)
    }

    fn details(&self, tool: &ToolCall, scene: &Scene, cx: &mut Context<Shell>) -> Vec<AnyElement> {
        let p = palette();
        let asking = !scene.asked.is_empty();
        let in_diff = |path: &PathBuf| tool.diffs().any(|diff| diff.path == *path);
        let mut shown: Vec<AnyElement> = Vec::new();
        if asking {
            let question = div()
                .font_weight(theme::STRONG)
                .text_color(p.text_strong)
                .child(permission_card::question(tool));
            shown.push(question.into_any_element());
        }
        for path in tool.paths.iter().filter(|path| !in_diff(path)) {
            shown.push(mono(path.display().to_string(), cx).into_any_element());
        }
        if let Some(command) = tool.command() {
            shown.push(block(command.to_string(), cx).into_any_element());
        }
        let bare = shown.is_empty() && self.panes.is_empty();
        if let Some(fields) = tool.fields().filter(|_| asking || bare) {
            shown.push(block(fields.to_string(), cx).into_any_element());
        }
        for (i, pane) in self.panes.iter().enumerate() {
            let id = SharedString::from(format!("tool-{}-{i}", scene.at));
            shown.push(match pane {
                Pane::Text(text) => text.render(id).into_any_element(),
                Pane::Diff(diff) => div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(space::ITEM_Y))
                    .child(mono(diff.path(), cx))
                    .child(diff.render(id, cx))
                    .into_any_element(),
                Pane::Other(kind) => div()
                    .text_color(p.text_dim)
                    .child(format!("Not shown here: {kind}"))
                    .into_any_element(),
            });
        }
        if shown.is_empty() {
            let nothing = div().text_color(p.text_dim).child("No details");
            shown.push(nothing.into_any_element());
        }
        for asked in &scene.asked.permissions {
            shown.push(permission_card::render(asked, cx));
        }
        shown
    }
}
