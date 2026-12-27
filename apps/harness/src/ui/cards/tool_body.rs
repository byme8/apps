#[cfg(test)]
mod tests;

use std::path::PathBuf;

use gpui::{AnyElement, App, Context, Entity, SharedString, div, prelude::*, px};
use ui_kit_gpui::highlight::{self, Lang};
use ui_kit_gpui::markdown_select::MarkdownText;
use ui_kit_gpui::theme::{palette, space};

use super::diff_pane::DiffPane;
use super::output::{TextPane, block, mono};
use crate::server::event::{ToolContent, ToolKind};
use crate::thread::tool_call::{Progress, ToolCall};
use crate::ui::pane::Pane;
use crate::ui::selectable::{selectable, selectable_path, selected_in};

const NO_DETAILS: &str = "No details";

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
    pub(super) command: Option<Entity<MarkdownText>>,
    pub(super) paths: Vec<Entity<MarkdownText>>,
    pub(super) other: Entity<MarkdownText>,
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
            paths: Vec::new(),
            other: selectable("Details", NO_DETAILS, cx),
            pieces: Vec::new(),
        };
        body.refresh(tool, cx);
        body
    }

    pub fn refresh(&mut self, tool: &ToolCall, cx: &mut Context<Pane>) {
        self.refresh_texts(tool, cx);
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

    fn refresh_texts(&mut self, tool: &ToolCall, cx: &mut Context<Pane>) {
        match (&self.command, tool.command()) {
            (_, None) => self.command = None,
            (Some(shown), Some(command)) if *shown.read(cx).text() == command => {}
            (_, Some(command)) => {
                let shown = selectable("Command", command, cx);
                let language = command_language(command);
                shown.update(cx, |shown, cx| {
                    shown.set_code(command.to_string(), language, cx);
                });
                self.command = Some(shown);
            }
        }
        let paths = tool.paths.iter();
        let paths = paths.filter(|path| !tool.diffs().any(|diff| diff.path == **path));
        let paths: Vec<&PathBuf> = paths.collect();
        let shown = self.paths.iter().map(|shown| shown.read(cx).text().clone());
        if !shown.eq(paths.iter().map(|path| path.display().to_string())) {
            let paths = paths.into_iter();
            self.paths = paths.map(|path| selectable_path(path, cx)).collect();
        }
        let other = tool.fields().unwrap_or(NO_DETAILS);
        if *self.other.read(cx).text() != other {
            self.other
                .update(cx, |shown, cx| shown.set_plain(other.to_string(), cx));
        }
    }

    pub fn selected_text(&self, cx: &App) -> Option<String> {
        let texts = self.command.iter().chain(&self.paths).chain([&self.other]);
        selected_in(texts, cx).or_else(|| {
            self.pieces.iter().find_map(|piece| match piece {
                Piece::Text(text) => text.selected_text(cx),
                Piece::Diff(diff) => selected_in([diff.path()].into_iter(), cx),
                Piece::Other(_) => None,
            })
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
            return self.opened(id, cx);
        }
        let p = palette();
        let mut shown: Vec<AnyElement> = Vec::new();
        for path in &self.paths {
            shown.push(mono(path.clone(), cx).into_any_element());
        }
        if let Some(command) = &self.command {
            shown.push(block(command.clone(), cx).into_any_element());
        }
        if tool.fields().is_some() {
            shown.push(block(self.other.clone(), cx).into_any_element());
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
                    .child(mono(diff.path().clone(), cx))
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
