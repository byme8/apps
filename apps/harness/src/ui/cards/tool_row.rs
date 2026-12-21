use std::path::{Path, PathBuf};

use gpui::{Context, Div, Window, div, prelude::*, px};
use ui_kit_gpui::dialog::path_text;
use ui_kit_gpui::spinner::spinner;
use ui_kit_gpui::theme::{palette, radius, space, text};
use ui_kit_gpui::{glyph, icons};

use super::tool_card::Scene;
use super::tool_glyph;
use crate::thread::tool_call::{Progress, ToolCall};
use crate::ui::pressable::pressable;
use crate::ui::shell::Shell;

const MARK_SIZE: f32 = 14.0;
const PATH_MIN_WIDTH: f32 = 40.0;

pub fn render(
    tool: &ToolCall,
    scene: &Scene,
    open: bool,
    counts: Option<(u32, u32)>,
    window: &mut Window,
    cx: &mut Context<Shell>,
) -> impl IntoElement + use<> {
    let p = palette();
    let at = scene.at;
    let title = tool.title.replace('\n', " ");
    let path = tool
        .main_path()
        .map(|path| short(path, scene.folders))
        .filter(|path| !title.contains(path.as_str()));
    let chevron = if open {
        icons::chevron_down(p.text_dim)
    } else {
        icons::chevron(p.text_dim)
    };
    let row = div()
        .id(("tool-row", at))
        .w_full()
        .min_w_0()
        .h(px(space::WIDE_BUTTON_HEIGHT))
        .px(px(space::INSET_PAD))
        .flex()
        .items_center()
        .gap(px(space::ITEM_X))
        .rounded(px(radius::CARD))
        .hover(move |s| s.bg(p.control_hover))
        .active(move |s| s.bg(p.control_active))
        .child(icons::glyph(
            tool_glyph::of(tool.kind),
            text::ICON,
            p.icon,
            cx,
        ))
        .child(
            div()
                .flex_shrink(1.0)
                .min_w_0()
                .truncate()
                .text_color(p.text)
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
        .child(chevron);
    pressable(row, title)
        .aria_expanded(open)
        .on_click(cx.listener(move |shell, _, _, cx| shell.toggle_card(at, cx)))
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

fn status(tool: &ToolCall, scene: &Scene, window: &mut Window, cx: &mut Context<Shell>) -> Div {
    let p = palette();
    let slot = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(space::ITEM_Y))
        .text_size(px(text::SMALL))
        .text_color(p.text_dim);
    if !scene.asked.is_empty() {
        let (mark, needs) = if scene.asked.permissions.is_empty() {
            (tool_glyph::QUESTION, "Needs an answer")
        } else {
            (glyph::SHIELD, "Needs permission")
        };
        return slot
            .text_color(p.text_strong)
            .child(icons::glyph(mark, MARK_SIZE, p.text_strong, cx))
            .child(needs);
    }
    match tool.progress() {
        Progress::Unfinished if scene.in_turn => {
            window.request_animation_frame();
            slot.child(spinner(scene.now, MARK_SIZE, p.text_dim))
        }
        Progress::Unfinished => slot.child("Not finished"),
        Progress::Done => slot.child(icons::check(p.success)),
        Progress::Failed => slot
            .text_color(p.danger_text)
            .child(icons::glyph(glyph::X, MARK_SIZE, p.danger_text, cx))
            .child("Failed"),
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
