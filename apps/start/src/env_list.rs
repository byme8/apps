use gpui::{ClickEvent, Context, Div, SharedString, div, prelude::*, px, relative};
use ui_kit_gpui::glyph::{CARET_DOWN, CARET_UP, X};
use ui_kit_gpui::inspect::named;
use ui_kit_gpui::theme::{palette, text};
use ui_kit_gpui::widgets::{button, icon_button, quiet_glyph_button};

use crate::env_editor::matches;
use crate::env_window::{EnvWindow, PAGE_PAD};
use crate::path_env;
use crate::settings_view::{card, section};

const SECTION_GAP: f32 = 28.0;
const CELL_PAD: f32 = 12.0;
const ROW_PAD_Y: f32 = 6.0;
const READ_ROW_PAD_Y: f32 = 8.0;
const ENTRY_GAP: f32 = 4.0;
const NAME_SHARE: f32 = 0.28;
const NAME_MIN: f32 = 160.0;
const NAME_MAX: f32 = 340.0;
const CARET_RIGHT: char = '\u{E13A}';

fn name_cell() -> Div {
    div()
        .flex_none()
        .w(relative(NAME_SHARE))
        .min_w(px(NAME_MIN))
        .max_w(px(NAME_MAX))
}

fn row(first: bool) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(CELL_PAD))
        .px(px(CELL_PAD))
        .py(px(ROW_PAD_Y))
        .when(!first, |r| r.border_t_1().border_color(palette().line))
}

fn header() -> Div {
    let p = palette();
    row(true)
        .text_size(px(text::SMALL))
        .text_color(p.text_dim)
        .border_b_1()
        .border_color(p.line)
        .child(name_cell().child("Name"))
        .child(div().flex_1().child("Value"))
}

fn note(message: impl Into<SharedString>) -> Div {
    row(true)
        .py(px(12.0))
        .text_color(palette().text_dim)
        .child(message.into())
}

fn missing_mark(entry: &str) -> Option<Div> {
    (!path_env::exists(entry)).then(|| {
        div()
            .flex_none()
            .px(px(4.0))
            .text_size(px(text::SMALL))
            .text_color(palette().danger_text)
            .child("Missing")
    })
}

fn entry_line(inner: Div) -> Div {
    div().flex().gap(px(CELL_PAD)).child(name_cell()).child(
        inner
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(ENTRY_GAP)),
    )
}

impl EnvWindow {
    pub fn page(&self, cx: &mut Context<Self>) -> Div {
        let query = self.query(cx);
        div()
            .flex()
            .flex_col()
            .gap(px(SECTION_GAP))
            .w_full()
            .px(px(PAGE_PAD))
            .py(px(20.0))
            .child(named("user vars", self.user_section(&query, cx)))
            .child(named("system vars", self.system_section(&query)))
    }

    fn user_section(&self, query: &str, cx: &mut Context<Self>) -> Div {
        let p = palette();
        let add = button("env-add", "Add variable", true).on_click(
            cx.listener(|w: &mut Self, _: &ClickEvent, window, cx| w.add_var(window, cx)),
        );
        let expanded_row = self.path_row();
        let mut list = card().child(header());
        let mut shown = 0;
        for (i, r) in self.rows.iter().enumerate() {
            let (name, value) = (r.name.read(cx).text(), r.value.read(cx).text());
            if !matches(query, name, value) {
                continue;
            }
            let region = format!("var {}", name.trim());
            let is_path = name.trim().eq_ignore_ascii_case("Path");
            let expanded = expanded_row == Some(i);
            let value_cell = match &self.path {
                Some(edit) if expanded => div().text_color(p.text_dim).child(format!(
                    "{} folders, one per line below",
                    edit.entries.len()
                )),
                _ => div().child(r.value.clone()),
            };
            let toggle = is_path.then(|| {
                let (glyph, label) = if expanded {
                    (CARET_DOWN, "Hide list")
                } else {
                    (CARET_RIGHT, "Edit as list")
                };
                quiet_glyph_button(("env-path", i), glyph, label, true).on_click(cx.listener(
                    move |w: &mut Self, _: &ClickEvent, window, cx| w.toggle_path(i, window, cx),
                ))
            });
            let line = row(shown == 0)
                .id(("env-row", i))
                .when(is_path, |l| l.anchor_scroll(Some(self.path_anchor.clone())))
                .child(name_cell().child(r.name.clone()))
                .child(value_cell.flex_1().min_w_0())
                .children(toggle)
                .child(
                    icon_button(("env-remove", i), X, None, true)
                        .aria_label("Remove variable")
                        .on_click(
                            cx.listener(move |w: &mut Self, _: &ClickEvent, window, cx| {
                                w.remove_var(i, window, cx)
                            }),
                        ),
                );
            list = list.child(named(region, line));
            if expanded {
                list = list.child(self.path_block(cx));
            }
            shown += 1;
        }
        if shown == 0 {
            list = list.child(note(if self.rows.is_empty() {
                "You have no variables of your own yet."
            } else {
                "No variables match."
            }));
        }
        section(&format!("Your variables ({})", self.rows.len()), Some(add)).child(list)
    }

    fn path_block(&self, cx: &mut Context<Self>) -> Div {
        let mut block = div()
            .flex()
            .flex_col()
            .gap(px(ROW_PAD_Y))
            .px(px(CELL_PAD))
            .pb(px(10.0));
        let Some(edit) = &self.path else {
            return block;
        };
        let count = edit.entries.len();
        for (i, e) in edit.entries.iter().enumerate() {
            let line = div()
                .child(div().flex_1().min_w_0().child(e.field.clone()))
                .children(missing_mark(e.field.read(cx).text()))
                .child(
                    icon_button(("path-up", i), CARET_UP, None, i > 0)
                        .aria_label("Move up")
                        .on_click(cx.listener(move |w: &mut Self, _: &ClickEvent, _, cx| {
                            w.move_path_entry(i, true, cx)
                        })),
                )
                .child(
                    icon_button(("path-down", i), CARET_DOWN, None, i + 1 < count)
                        .aria_label("Move down")
                        .on_click(cx.listener(move |w: &mut Self, _: &ClickEvent, _, cx| {
                            w.move_path_entry(i, false, cx)
                        })),
                )
                .child(
                    icon_button(("path-remove", i), X, None, true)
                        .aria_label("Remove folder")
                        .on_click(
                            cx.listener(move |w: &mut Self, _: &ClickEvent, window, cx| {
                                w.remove_path_entry(i, window, cx)
                            }),
                        ),
                );
            block = block.child(entry_line(line));
        }
        let add = div()
            .child(div().flex_1().min_w_0().child(edit.add.clone()))
            .child(button("path-add", "Add folder", true).on_click(cx.listener(
                |w: &mut Self, _: &ClickEvent, window, cx| w.add_path_entry(window, cx),
            )));
        block.child(entry_line(add))
    }

    fn system_section(&self, query: &str) -> Div {
        let p = palette();
        let mut list = card().child(header());
        let mut shown = 0;
        for v in self
            .system
            .iter()
            .filter(|v| matches(query, &v.name, &v.value))
        {
            let value = if v.name.eq_ignore_ascii_case("Path") {
                path_env::split(&v.value).into_iter().fold(
                    div().flex().flex_col().gap(px(2.0)),
                    |col, entry| {
                        let mark = missing_mark(&entry);
                        col.child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(ENTRY_GAP))
                                .child(entry)
                                .children(mark),
                        )
                    },
                )
            } else {
                div().child(v.value.clone())
            };
            let region = format!("var {}", v.name);
            list = list.child(named(
                region,
                row(shown == 0)
                    .items_start()
                    .py(px(READ_ROW_PAD_Y))
                    .text_color(p.text_dim)
                    .child(name_cell().child(v.name.clone()))
                    .child(value.flex_1().min_w_0()),
            ));
            shown += 1;
        }
        if shown == 0 {
            list = list.child(note("No system variables match."));
        }
        section(
            &format!("System variables ({}), read only", self.system.len()),
            None,
        )
        .child(list)
    }
}
