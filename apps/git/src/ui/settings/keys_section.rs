use gpui::{App, ClickEvent, Context, Div, SharedString, div, prelude::*, px};
use ui_kit_gpui::settings_page::{card, dim, row, section, small_dim};
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::{button, keycaps, primary_button, quiet_button};

use super::SettingsWindow;
use super::key_record::{Clash, Owner, Recording};
use crate::keymap_file;
use crate::ui::key_check::{effective, overridden};
use crate::ui::key_label::text_label;
use crate::ui::key_table::{GROUPS, KeyEntry, known, table};
use crate::ui::keymap_live::{self, KeymapState};

const TITLE_WIDTH: f32 = 220.0;
const FILTER_WIDTH: f32 = 180.0;
const PROMPT: &str = "Press keys... Esc cancels, Backspace clears";
const RESET_ALL_ASK: &str = "Reset every binding to its default?";

fn matches(entry: &KeyEntry, keys: &[String], query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let hit = |s: &str| s.to_lowercase().contains(query);
    hit(entry.title) || hit(entry.group) || keys.iter().any(|k| hit(k) || hit(&text_label(k)))
}

fn key_caps(keys: &[String]) -> Div {
    if keys.is_empty() {
        return dim("None");
    }
    let mut caps = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(space::ITEM_X));
    for key in keys {
        let label = text_label(key);
        let mut strokes = div().flex().items_center().gap(px(space::ITEM_X / 2.0));
        for stroke in label.split(' ') {
            strokes = strokes.child(keycaps(stroke));
        }
        caps = caps.child(strokes);
    }
    caps
}

fn error_lines(state: &KeymapState) -> Vec<Div> {
    let danger = |text: String| {
        div()
            .text_color(palette().danger_text)
            .child(SharedString::from(text))
    };
    let mut out: Vec<Div> = state
        .error
        .iter()
        .map(|e| {
            danger(format!(
                "Keymap file not applied: {e}. The last good bindings stay."
            ))
        })
        .collect();
    if state.error.is_some() {
        out.push(danger(keymap_live::BROKEN.into()));
    }
    out.extend(
        state
            .issues
            .iter()
            .map(|i| danger(format!("Keymap file entry ignored: {}", i.text()))),
    );
    out
}

impl SettingsWindow {
    fn with_keymap_file(&mut self, cx: &mut Context<Self>, act: fn(&std::path::Path, &mut App)) {
        let Some(path) = keymap_file::path() else {
            self.note = Some("Git has no settings folder, so there is no keymap file.".into());
            cx.notify();
            return;
        };
        match keymap_file::ensure_default(&path, &known()) {
            Ok(()) => {
                self.note = None;
                act(&path, cx);
            }
            Err(e) => self.note = Some(format!("Keymap file not written: {e}").into()),
        }
        cx.notify();
    }

    fn keys_aside(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .items_center()
            .gap(px(space::ITEM_X))
            .child(div().w(px(FILTER_WIDTH)).child(self.filter.clone()))
            .child(
                quiet_button("keys-reset-all", "Reset all", true)
                    .on_click(cx.listener(|s, _: &ClickEvent, _, cx| s.ask_reset_all(cx))),
            )
            .child(
                button("keys-edit", "Edit keymap file", true).on_click(cx.listener(
                    |s, _: &ClickEvent, _, cx| {
                        s.with_keymap_file(cx, |p, cx| cx.open_with_system(p))
                    },
                )),
            )
            .child(
                button("keys-reveal", "Show in folder", true).on_click(cx.listener(
                    |s, _: &ClickEvent, _, cx| s.with_keymap_file(cx, |p, cx| cx.reveal_path(p)),
                )),
            )
    }

    fn confirm_reset_all(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(space::ITEM_X))
            .child(div().text_color(palette().text_strong).child(RESET_ALL_ASK))
            .child(
                primary_button("keys-reset-all-yes", "Reset all", palette().danger, true)
                    .on_click(cx.listener(|s, _: &ClickEvent, _, cx| s.reset_all(cx))),
            )
            .child(
                button("keys-reset-all-no", "Cancel", true)
                    .on_click(cx.listener(|s, _: &ClickEvent, _, cx| s.stop_record(cx))),
            )
    }

    fn clash_cell(&self, clash: &Clash, cx: &mut Context<Self>) -> Div {
        let text = match &clash.owner {
            Owner::Git(other) => format!("Also used by {} ({})", other.title, other.group),
            Owner::Kit(name) => format!("Used by {name}; choose another key"),
        };
        let accept = matches!(clash.owner, Owner::Git(_)).then(|| {
            button("keys-accept", "Replace", true)
                .on_click(cx.listener(|s, _: &ClickEvent, _, cx| s.accept_clash(cx)))
        });
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(space::ITEM_X))
            .child(key_caps(std::slice::from_ref(&clash.keys)))
            .child(div().text_color(palette().danger_text).child(text))
            .children(accept)
            .child(
                quiet_button("keys-cancel", "Cancel", true)
                    .on_click(cx.listener(|s, _: &ClickEvent, _, cx| s.stop_record(cx))),
            )
    }

    fn key_cell(&self, index: usize, keys: &[String], cx: &mut Context<Self>) -> gpui::AnyElement {
        let recording = match &self.record {
            Some(Recording::Keys(rec)) if rec.index == index => Some(rec),
            _ => None,
        };
        match recording {
            Some(rec) => match &rec.clash {
                Some(clash) => self.clash_cell(clash, cx).flex_1().into_any_element(),
                None => div()
                    .flex_1()
                    .text_color(palette().text_strong)
                    .child(PROMPT)
                    .into_any_element(),
            },
            None => div()
                .id(("keys-cell", index))
                .flex_1()
                .min_h(px(space::CONTROL_HEIGHT))
                .flex()
                .items_center()
                .cursor_pointer()
                .child(key_caps(keys))
                .on_click(cx.listener(move |s, _: &ClickEvent, window, cx| {
                    s.start_record(index, window, cx)
                }))
                .into_any_element(),
        }
    }

    pub(super) fn keys_section(&self, cx: &mut Context<Self>) -> Div {
        let state = keymap_live::state(cx);
        let query = self.filter.read(cx).text().trim().to_lowercase();
        let aside = self.keys_aside(cx);
        let mut body = section("Key bindings", Some(aside))
            .gap(px(space::ITEM_X))
            .children(error_lines(&state))
            .children(
                matches!(self.record, Some(Recording::ConfirmResetAll))
                    .then(|| self.confirm_reset_all(cx)),
            )
            .children(state.path.as_ref().map(|p| {
                small_dim(format!(
                    "Click a binding to record new keys. Saved to {}",
                    p.display()
                ))
            }));
        let mut shown = 0;
        for group in GROUPS {
            let mut list = card();
            let mut first = true;
            for (index, entry) in table().iter().enumerate().filter(|(_, e)| e.group == group) {
                let keys = effective(entry, &state.file);
                if !matches(entry, &keys, &query) {
                    continue;
                }
                let changed = overridden(entry, &state.file);
                list = list.child(
                    row(first)
                        .child(div().w(px(TITLE_WIDTH)).flex_none().child(entry.title))
                        .child(self.key_cell(index, &keys, cx))
                        .child(quiet_button(("keys-reset", index), "Reset", changed).when(
                            changed,
                            |b| {
                                b.on_click(cx.listener(move |s, _: &ClickEvent, _, cx| {
                                    s.reset_keys(index, cx)
                                }))
                            },
                        )),
                );
                first = false;
            }
            if !first {
                shown += 1;
                body = body.child(small_dim(group)).child(list);
            }
        }
        if shown == 0 {
            body = body.child(small_dim("No action or key matches the search."));
        }
        body
    }
}
