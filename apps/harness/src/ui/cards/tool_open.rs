use gpui::{AnyElement, Context, Div, Entity, Rgba, SharedString, div, prelude::*, px};
use ui_kit_gpui::markdown_select::MarkdownText;
use ui_kit_gpui::theme::{self, ModeKind, palette, radius, space, text};

use super::output::detail;
use super::tool_body::{Home, Piece, ToolBody};
use crate::ui::pane::Pane;

const HEAD_FILL: f32 = 0.05;
const FILE_EDGE_DARK: f32 = 0.5;
const FILE_EDGE_LIGHT: f32 = 0.7;
const PATH_GAP: f32 = 4.0;
const COMMAND_ABOVE: f32 = 4.0;
const PROMPT: &str = "$";

fn region(pad_x: f32) -> Div {
    div().w_full().min_w_0().px(px(pad_x)).py(px(space::ITEM_Y))
}

fn command_card(command: &Entity<MarkdownText>, cx: &Context<Pane>) -> Div {
    let p = palette();
    let line = detail(command.clone(), cx)
        .text_size(px(text::SMALL))
        .line_height(px(text::LINE_SMALL))
        .text_color(p.text);
    let prompt = detail(PROMPT, cx)
        .w_auto()
        .flex_none()
        .text_size(px(text::SMALL))
        .line_height(px(text::LINE_SMALL));
    let head = region(space::INSET_PAD)
        .flex()
        .gap(px(space::ITEM_X))
        .bg(theme::tint(p.text, HEAD_FILL))
        .child(prompt)
        .child(line);
    card(radius::BUTTON)
        .mt(px(COMMAND_ABOVE))
        .border_color(p.line)
        .bg(p.popover)
        .child(head)
}

fn file_edge() -> Rgba {
    let p = palette();
    let share = match theme::mode() {
        ModeKind::Dark => FILE_EDGE_DARK,
        ModeKind::Light => FILE_EDGE_LIGHT,
    };
    theme::lerp(p.canvas, p.line, share)
}

fn card(radius: f32) -> Div {
    div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(px(radius))
        .border_1()
}

impl ToolBody {
    pub(super) fn opened(&self, id: &str, cx: &mut Context<Pane>) -> Vec<AnyElement> {
        let command = self.command.as_ref();
        let command = command.map(|command| command_card(command, cx));
        let is_command = command.is_some();
        let pad = if is_command {
            space::INSET_PAD
        } else {
            space::BUTTON_PAD_X
        };
        let edge = if is_command {
            palette().line
        } else {
            file_edge()
        };
        let mut frame = command;
        let paths = self.paths.iter();
        let mut regions: Vec<Div> = paths
            .map(|path| detail(path.clone(), cx).text_color(palette().text))
            .collect();
        let ruled = if is_command { 0 } else { regions.len() };
        if !regions.is_empty() && frame.is_none() {
            frame = Some(card(radius::ROW).border_color(edge));
        }
        let mut loose: Vec<AnyElement> = Vec::new();
        for (i, piece) in self.pieces.iter().enumerate() {
            let id = SharedString::from(format!("{id}-{i}"));
            let shown = match piece {
                Piece::Text(text) => text.render(id, Home::Conversation, cx),
                Piece::Other(kind) => detail(format!("Not shown here: {kind}"), cx),
                Piece::Diff(diff) => {
                    let changed = div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .gap(px(PATH_GAP))
                        .child(detail(diff.path().clone(), cx).text_color(palette().text))
                        .child(diff.render(id, cx));
                    loose.push(changed.into_any_element());
                    continue;
                }
            };
            if frame.is_some() {
                regions.push(shown);
            } else {
                loose.push(shown.into_any_element());
            }
        }
        let framed = frame.map(|frame| {
            let regions = regions.into_iter().enumerate().map(|(at, part)| {
                region(pad)
                    .when(at == ruled, |d| d.border_t_1().border_color(edge))
                    .child(part)
            });
            frame.children(regions).into_any_element()
        });
        let mut shown: Vec<AnyElement> = framed.into_iter().chain(loose).collect();
        if shown.is_empty() {
            shown.push(detail(self.other.clone(), cx).into_any_element());
        }
        shown
    }
}
