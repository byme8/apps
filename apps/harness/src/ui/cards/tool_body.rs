#[cfg(test)]
mod tests;

use std::path::PathBuf;

use gpui::{AnyElement, App, Context, SharedString, div, prelude::*, px};
use ui_kit_gpui::highlight::{self, HighlightedText, Lang};
use ui_kit_gpui::theme::{palette, space};

use super::diff_pane::DiffPane;
use super::output::{TextPane, block, mono};
use crate::server::event::{ToolContent, ToolKind};
use crate::thread::tool_call::{Progress, ToolCall};
use crate::ui::pane::Pane;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Home {
    Conversation,
    Panel,
}

pub(super) enum Piece {
    Diff(DiffPane),
    Text(TextPane),
    Other(String),
}

pub struct ToolBody {
    home: Home,
    content: Vec<ToolContent>,
    language: Option<Lang>,
    pub(super) command: Option<HighlightedText>,
    pub(super) pieces: Vec<Piece>,
}

fn command_language(command: &str) -> Option<Lang> {
    let fits = !cfg!(windows) || highlight::fits(Lang::Bash, command);
    fits.then_some(Lang::Bash)
}

fn file_language(tool: &ToolCall) -> Option<Lang> {
    match tool.paths.as_slice() {
        [path] if tool.kind == ToolKind::Read && tool.progress() == Progress::Done => {
            highlight::language_for_path(path)
        }
        _ => None,
    }
}

impl ToolBody {
    pub fn new(home: Home, tool: &ToolCall, cx: &mut Context<Pane>) -> Self {
        let mut body = Self {
            home,
            content: Vec::new(),
            language: None,
            command: None,
            pieces: Vec::new(),
        };
        body.refresh(tool, cx);
        body
    }

    pub fn refresh(&mut self, tool: &ToolCall, cx: &mut Context<Pane>) {
        let command = tool.command();
        if self.command.as_ref().map(HighlightedText::text) != command {
            self.command = command.map(|command| {
                HighlightedText::new(command.to_string(), command_language(command))
            });
        }
        let language = file_language(tool);
        if self.content == tool.content && self.language == language {
            return;
        }
        self.language = language;
        let home = self.home;
        let mut old = std::mem::take(&mut self.pieces);
        self.pieces = tool
            .content
            .iter()
            .map(|content| match content {
                ToolContent::Text(text) => {
                    let kept = old.iter().position(|piece| matches!(piece, Piece::Text(_)));
                    let pane = match kept.map(|at| old.remove(at)) {
                        Some(Piece::Text(pane)) => pane,
                        _ => TextPane::new(cx),
                    };
                    pane.show(text, language, cx);
                    Piece::Text(pane)
                }
                ToolContent::Other(kind) => Piece::Other(kind.clone()),
                ToolContent::Diff(diff) => {
                    let kept = old
                        .iter()
                        .position(|piece| matches!(piece,Piece::Diff(shown) if shown.shows(diff)));
                    kept.map_or_else(
                        || Piece::Diff(DiffPane::new(diff, home, cx)),
                        |at| old.remove(at),
                    )
                }
            })
            .collect();
        self.content.clone_from(&tool.content);
    }

    pub fn selected_text(&self, cx: &App) -> Option<String> {
        self.pieces.iter().find_map(|piece| match piece {
            Piece::Text(text) => text.selected_text(cx),
            Piece::Diff(_) | Piece::Other(_) => None,
        })
    }

    pub fn counts(&self) -> Option<(u32, u32)> {
        let diffs = self.pieces.iter().filter_map(|piece| match piece {
            Piece::Diff(diff) => diff.counts(),
            Piece::Text(_) | Piece::Other(_) => None,
        });
        diffs.reduce(|(a, r), (added, removed)| (a + added, r + removed))
    }

    pub fn details(&self, tool: &ToolCall, id: &str, cx: &mut Context<Pane>) -> Vec<AnyElement> {
        if self.home == Home::Conversation {
            return self.opened(tool, id, cx);
        }
        let p = palette();
        let in_diff = |path: &PathBuf| tool.diffs().any(|diff| diff.path == *path);
        let mut shown: Vec<AnyElement> = Vec::new();
        for path in tool.paths.iter().filter(|path| !in_diff(path)) {
            shown.push(mono(path.display().to_string(), cx).into_any_element());
        }
        if let Some(command) = &self.command {
            shown.push(block(command.styled(), cx).into_any_element());
        }
        if let Some(fields) = tool.fields() {
            shown.push(block(fields.to_string(), cx).into_any_element());
        }
        for (i, piece) in self.pieces.iter().enumerate() {
            let id = SharedString::from(format!("{id}-{i}"));
            shown.push(match piece {
                Piece::Text(text) => text.render(id, self.home, cx).into_any_element(),
                Piece::Diff(diff) => div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(space::ITEM_Y))
                    .child(mono(diff.path(), cx))
                    .child(diff.render(id, cx))
                    .into_any_element(),
                Piece::Other(kind) => div()
                    .text_color(p.text_dim)
                    .child(format!("Not shown here: {kind}"))
                    .into_any_element(),
            });
        }
        shown
    }
}
