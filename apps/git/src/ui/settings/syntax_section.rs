use std::path::PathBuf;

use gpui::{App, ClickEvent, Context, Div, SharedString, div, prelude::*, px};
use ui_kit_gpui::code_excerpt::code_excerpt;
use ui_kit_gpui::diff_view::mono_family;
use ui_kit_gpui::settings_page::{CELL_PAD, card, row, section, small_dim};
use ui_kit_gpui::syntax_report::{RoleContrast, contrast_report};
use ui_kit_gpui::syntax_store::{self, hex_text};
use ui_kit_gpui::theme::{ModeKind, mode, palette, radius, space, syntax_colors};
use ui_kit_gpui::widgets::button;

use super::SettingsWindow;

const SWATCH: f32 = 14.0;
const NAME_WIDTH: f32 = 110.0;
const HEX_WIDTH: f32 = 80.0;

fn colours_file(cx: &App) -> Option<PathBuf> {
    syntax_store::status(cx).path
}

fn contrast_note(r: &RoleContrast) -> Div {
    let p = palette();
    let (value, on) = r.lowest();
    if r.passes() {
        div()
            .text_color(p.text_dim)
            .child(format!("{value:.2} on {on}"))
    } else {
        div()
            .text_color(p.danger_text)
            .child(format!("{value:.2} on {on}, under {}", r.min))
    }
}

impl SettingsWindow {
    fn with_file(&mut self, cx: &mut Context<Self>, act: fn(&PathBuf, &mut App)) {
        let Some(path) = colours_file(cx) else {
            self.note = Some("Git has no settings folder, so there is no colours file.".into());
            cx.notify();
            return;
        };
        match syntax_store::ensure_default(&path) {
            Ok(()) => {
                self.note = None;
                act(&path, cx);
            }
            Err(e) => self.note = Some(format!("Colours file not written: {e}").into()),
        }
        cx.notify();
    }

    fn file_buttons(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .gap(px(space::ITEM_X))
            .child(
                button("settings-edit-colours", "Edit colours file", true).on_click(cx.listener(
                    |s, _: &ClickEvent, _, cx| {
                        s.with_file(cx, |path, cx| cx.open_with_system(path))
                    },
                )),
            )
            .child(
                button("settings-reveal-colours", "Show in folder", true).on_click(cx.listener(
                    |s, _: &ClickEvent, _, cx| s.with_file(cx, |path, cx| cx.reveal_path(path)),
                )),
            )
    }

    fn role_rows(&self) -> Div {
        let colors = syntax_colors();
        let used = &self.used;
        let mut list = card();
        for (i, r) in contrast_report(&colors, palette()).iter().enumerate() {
            let color = colors.color(r.role, palette().text);
            let unused = !used.contains_key(r.role.name());
            list = list.child(
                row(i == 0)
                    .child(
                        div()
                            .flex_none()
                            .size(px(SWATCH))
                            .rounded(px(radius::MARK))
                            .border_1()
                            .border_color(palette().line_strong)
                            .bg(color),
                    )
                    .child(
                        div()
                            .w(px(NAME_WIDTH))
                            .text_color(color)
                            .child(r.role.name()),
                    )
                    .child(div().w(px(HEX_WIDTH)).child(hex_text(color)))
                    .child(contrast_note(r))
                    .when(unused, |d| {
                        d.child(small_dim("not used by Git's languages"))
                    }),
            );
        }
        list
    }

    pub(super) fn syntax_section(&self, cx: &mut Context<Self>) -> Div {
        let status = syntax_store::status(cx);
        let shown = match mode() {
            ModeKind::Dark => "Showing Dark values",
            ModeKind::Light => "Showing Light values",
        };
        let from = status
            .path
            .as_ref()
            .map_or(String::new(), |p| format!(" from {}", p.display()));
        let error = status.error.map(|e| {
            div()
                .text_color(palette().danger_text)
                .child(SharedString::from(format!(
                    "Colours file not applied: {e}. The last good colours stay."
                )))
        });
        let buttons = self.file_buttons(cx);
        let excerpts = self.samples.iter().map(|s| {
            div()
                .p(px(CELL_PAD))
                .child(code_excerpt(&s.lines, 1, None, None, &s.spans, cx))
        });
        section("Syntax colours", Some(buttons))
            .gap(px(space::ITEM_X))
            .children(error)
            .child(small_dim(format!("{shown}{from}")))
            .child(card().font_family(mono_family(cx)).children(excerpts))
            .child(self.role_rows())
    }
}
