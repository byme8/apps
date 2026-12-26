use std::path::{Path, PathBuf};

use gpui::{App, Context, Div, ElementId, Stateful, Window, div, prelude::*, px};
use ui_kit_gpui::dialog::path_text;
use ui_kit_gpui::spinner::spinner;
use ui_kit_gpui::theme::{palette, radius, space, stroke, text};
use ui_kit_gpui::{glyph, icons};

use super::tool_card::Scene;
use super::tool_glyph;
use crate::server::event::ToolKind;
use crate::thread::tool_call::{Progress, ToolCall};
use crate::ui::pane::{Pane, PaneEvent};
use crate::ui::pressable::pressable;

const GLYPH_SIZE: f32 = 16.0;
pub const MARK_SIZE: f32 = 14.0;
const PATH_MIN_WIDTH: f32 = 40.0;
pub const INSET: f32 = 2.0;
pub const HEIGHT: f32 = 24.0;
pub const LINE_HEIGHT: f32 = HEIGHT + 2.0 * INSET;
const GLYPH_GAP: f32 = 10.0;
const CHEVRON_SIZE: f32 = 12.0;
const CARET_RIGHT: char = '\u{E13A}';
const GROUP: &str = "tool-row-group";

pub fn render(
    tool: &ToolCall,
    scene: &Scene,
    open: bool,
    counts: Option<(u32, u32)>,
    window: &mut Window,
    cx: &mut Context<Pane>,
) -> impl IntoElement + use<> {
    let p = palette();
    let at = scene.at;
    let title = tool.title.replace('\n', " ");
    let path = tool
        .main_path()
        .map(|path| short(path, scene.folders))
        .filter(|path| !title.contains(path.as_str()));
    let is_failed = tool.progress() == Progress::Failed;
    let is_done = scene.asked.is_empty() && tool.progress() == Progress::Done;
    let name = if is_done {
        format!("{title}, done")
    } else {
        title.clone()
    };
    let row = line(("tool-row", at), tool.kind, is_failed, cx)
        .child(
            div()
                .flex_shrink(1.0)
                .min_w_0()
                .truncate()
                .text_color(p.text_dim)
                .child(title.clone()),
        )
        .child(match path {
            Some(path) => path_text(("tool-path", at), path)
                .flex_1()
                .min_w(px(PATH_MIN_WIDTH))
                .text_color(p.text_dim)
                .into_any_element(),
            None => div().flex_1().into_any_element(),
        })
        .children(counts.map(changed_lines))
        .child(status(tool, scene, window, cx))
        .when(scene.link.is_none(), |row| row.child(chevron(open, cx)));
    let row = pressable(row, title).border_2().aria_label(name);
    match scene.link {
        Some(thread) => {
            row.on_click(cx.listener(move |_, _, _, cx| cx.emit(PaneEvent::OpenThread(thread))))
        }
        None => row
            .aria_expanded(open)
            .on_click(cx.listener(move |pane, _, _, cx| pane.toggle_card(at, cx))),
    }
}

pub fn run_line(
    at: usize,
    did: String,
    kind: ToolKind,
    open: bool,
    cx: &mut Context<Pane>,
) -> impl IntoElement + use<> {
    let shown = div()
        .flex_1()
        .min_w_0()
        .truncate()
        .text_color(palette().text_dim)
        .child(did.clone());
    let row = line(("tool-run", at), kind, false, cx)
        .child(shown)
        .child(chevron(open, cx));
    pressable(row, did)
        .border_2()
        .aria_expanded(open)
        .on_click(cx.listener(move |pane, _, _, cx| pane.toggle_run(at, cx)))
}

fn line(id: impl Into<ElementId>, kind: ToolKind, is_failed: bool, cx: &App) -> Stateful<Div> {
    div()
        .id(id)
        .min_w_0()
        .m(px(INSET))
        .h(px(HEIGHT))
        .pl(px(space::ROW_INSET_X - INSET - stroke::BOLD))
        .flex()
        .items_center()
        .gap(px(GLYPH_GAP))
        .rounded(px(radius::ROW))
        .text_size(px(text::READING))
        .line_height(px(text::LINE_READING))
        .group(GROUP)
        .child(icons::glyph(
            tool_glyph::of(kind),
            GLYPH_SIZE,
            tool_glyph::color(is_failed),
            cx,
        ))
}

pub fn shown_chevron(open: bool, cx: &App) -> Div {
    let caret = if open { glyph::CARET_DOWN } else { CARET_RIGHT };
    div().flex_none().child(icons::glyph(
        caret,
        CHEVRON_SIZE,
        tool_glyph::color(false),
        cx,
    ))
}

fn chevron(open: bool, cx: &App) -> Div {
    shown_chevron(open, cx)
        .opacity(if open { 1.0 } else { 0.0 })
        .group_hover(GROUP, |s| s.opacity(1.0))
}

fn changed_lines((added, removed): (u32, u32)) -> Div {
    let p = palette();
    let count = |shown: String, color| div().text_color(color).child(shown);
    div()
        .flex()
        .flex_none()
        .gap(px(space::ITEM_Y))
        .text_size(px(text::SMALL))
        .child(count(format!("+{added}"), p.success))
        .child(count(format!("-{removed}"), p.danger_text))
}

fn status(tool: &ToolCall, scene: &Scene, window: &mut Window, cx: &mut Context<Pane>) -> Div {
    let p = palette();
    let slot = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(space::ITEM_Y))
        .text_size(px(text::SMALL))
        .text_color(p.text_dim);
    if !scene.asked.is_empty() {
        let (mark, needs, color) = if scene.asked.permissions.is_empty() {
            (glyph::QUESTION, "Needs an answer", p.asking)
        } else {
            (glyph::SHIELD, "Needs permission", p.modified)
        };
        return slot
            .text_color(color)
            .child(icons::glyph(mark, MARK_SIZE, color, cx))
            .child(needs);
    }
    match tool.progress() {
        Progress::Unfinished if scene.in_turn => {
            window.request_animation_frame();
            slot.child(spinner(scene.now, MARK_SIZE, p.text_dim))
        }
        Progress::Unfinished => slot.child("Not finished"),
        Progress::Done => slot,
        Progress::Failed => slot.text_color(p.danger_text).child("Failed"),
        Progress::Declined => slot.child("Declined"),
        Progress::Rejected => slot.child("Rejected"),
        Progress::Withdrawn => slot.child("Withdrawn"),
        Progress::Cancelled => slot.child("Cancelled"),
    }
}

fn short(path: &Path, folders: &[PathBuf]) -> String {
    let inside = folders
        .iter()
        .find_map(|folder| path.strip_prefix(folder).ok());
    let shown = inside.filter(|inside| !inside.as_os_str().is_empty());
    shown.unwrap_or(path).display().to_string()
}
