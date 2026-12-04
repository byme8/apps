use std::collections::HashSet;
use std::time::{Duration, Instant};

use gpui::{AnyElement, ClickEvent, Context, IntoElement, Window, div, list, prelude::*, px};
use ui_kit_gpui::columns::empty_note;
use ui_kit_gpui::glyph;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::scrollbar::scrollbar;
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::{primary_button, quiet_glyph_button, tip};

use super::changes::{ChangeRow, Group, RowKey};
use super::keys::{
    Collapse, CommitChanges, DiscardSelected, Down, End, Expand, Home, Open, PageDown, PageUp,
    StageAndNext, Up, chord_label,
};
use super::layout::fade_from_zero;
use super::shell::Shell;

const BIG_STEP: isize = 1 << 20;
const MOVE_FADE: Duration = Duration::from_millis(180);

#[derive(Default)]
struct Moves {
    keys: Vec<RowKey>,
    fresh: Vec<(Group, String, Instant)>,
}

impl Moves {
    fn sync(&mut self, keys: Vec<RowKey>, now: Instant) {
        if keys != self.keys {
            let old: HashSet<(Group, &str)> = self
                .keys
                .iter()
                .map(|k| (k.group, k.path.as_str()))
                .collect();
            let old_paths: HashSet<&str> = self.keys.iter().map(|k| k.path.as_str()).collect();
            let moved: Vec<_> = keys
                .iter()
                .filter(|k| {
                    !old.contains(&(k.group, k.path.as_str()))
                        && old_paths.contains(k.path.as_str())
                })
                .map(|k| (k.group, k.path.clone(), now))
                .collect();
            self.fresh.extend(moved);
            self.keys = keys;
        }
        self.fresh
            .retain(|(_, _, at)| now.saturating_duration_since(*at) < MOVE_FADE);
    }

    fn moved(&self, group: Group, path: &str) -> bool {
        self.fresh.iter().any(|(g, p, _)| *g == group && p == path)
    }
}

impl Shell {
    fn commit_box(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let p = palette();
        let open = window.use_keyed_state("description-open", cx, |_, _| false);
        let has_body = !self.changes.body.read(cx).text().is_empty();
        let shown = has_body || *open.read(cx);
        let body = self.changes.body.clone();
        let disclosure = quiet_glyph_button(
            "description-toggle",
            if shown {
                glyph::CARET_UP
            } else {
                glyph::CARET_DOWN
            },
            "Description",
            !has_body,
        )
        .flex_none()
        .hoverable_tooltip(tip(if has_body {
            "Clear the description to hide it"
        } else if shown {
            "Hide the description"
        } else {
            "Add a description below the message"
        }))
        .on_click(move |_, window, cx| {
            let now = !*open.read(cx);
            open.update(cx, |o, cx| {
                *o = now;
                cx.notify();
            });
            if now {
                body.update(cx, |f, cx| f.focus(window, cx));
            }
        });
        let can = self.can_commit(cx);
        let hint = if self.changes.staged_count() == 0 {
            "Stage a change to commit it".to_string()
        } else if !can && !self.busy() {
            "Write a commit message first".to_string()
        } else {
            format!("Commit the staged changes ({})", chord_label("enter"))
        };
        div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(space::ITEM_Y))
            .p(px(space::ITEM_X))
            .child(self.changes.summary.clone())
            .child(div().flex().child(disclosure))
            .when(shown, |d| d.child(self.changes.body.clone()))
            .child(
                primary_button("commit", "Commit", p.accent, can)
                    .justify_center()
                    .hoverable_tooltip(tip(hint))
                    .on_click(cx.listener(|shell, _: &ClickEvent, _, cx| shell.commit_changes(cx))),
            )
    }

    pub fn changes_pane(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        self.ensure_changes_diff(window, cx);
        let note = if !self.changes.loaded {
            Some(empty_note("Loading changes..."))
        } else if let Some(error) = self.changes.error.clone() {
            Some(empty_note(error).text_color(palette().danger_text))
        } else if self.changes.entries.is_empty() {
            Some(empty_note("No changes. The working tree is clean."))
        } else {
            None
        };
        let now = cx.background_executor().now();
        let keys = self.changes.file_keys();
        let moves = window.use_keyed_state("change-moves", cx, |_, _| Moves::default());
        moves.update(cx, |m, _| m.sync(keys, now));
        let focused = self
            .changes
            .sel
            .as_ref()
            .and_then(|k| self.changes.row_of(k));
        let rows = list(
            self.changes.list.clone(),
            cx.processor(move |shell: &mut Shell, i: usize, window, cx| {
                let row = shell.change_row(i, focused, window, cx);
                match shell.changes.rows.get(i) {
                    Some(ChangeRow::File(g, e, _)) if moves.read(cx).moved(*g, &e.path) => {
                        fade_from_zero(format!("moved-{g:?}-{}", e.path), MOVE_FADE, row)
                    }
                    _ => row,
                }
            }),
        )
        .flex_1()
        .min_h_0();
        let on_list = |shell: &Shell, window: &Window| shell.changes.focus.is_focused(window);
        div()
            .flex()
            .flex_col()
            .size_full()
            .on_action(cx.listener(move |s, _: &Up, w, cx| {
                if on_list(s, w) {
                    s.step_change(-1, cx)
                } else {
                    cx.propagate()
                }
            }))
            .on_action(cx.listener(move |s, _: &Down, w, cx| {
                if on_list(s, w) {
                    s.step_change(1, cx)
                } else {
                    cx.propagate()
                }
            }))
            .on_action(cx.listener(move |s, _: &Home, w, cx| {
                if on_list(s, w) {
                    s.step_change(-BIG_STEP, cx)
                } else {
                    cx.propagate()
                }
            }))
            .on_action(cx.listener(move |s, _: &End, w, cx| {
                if on_list(s, w) {
                    s.step_change(BIG_STEP, cx)
                } else {
                    cx.propagate()
                }
            }))
            .on_action(cx.listener(move |s, _: &PageUp, w, cx| {
                if on_list(s, w) {
                    s.step_change(-s.change_page(), cx)
                } else {
                    cx.propagate()
                }
            }))
            .on_action(cx.listener(move |s, _: &PageDown, w, cx| {
                if on_list(s, w) {
                    s.step_change(s.change_page(), cx)
                } else {
                    cx.propagate()
                }
            }))
            .on_action(cx.listener(move |s, _: &DiscardSelected, w, cx| {
                match s.changes.sel.clone().filter(|_| on_list(s, w)) {
                    Some(key) => s.discard_change(&key, w, cx),
                    None => cx.propagate(),
                }
            }))
            .on_action(cx.listener(move |s, _: &Open, w, cx| {
                match s.changes.sel.clone().filter(|_| on_list(s, w)) {
                    Some(key) => s.toggle_stage(&key, cx),
                    None => cx.propagate(),
                }
            }))
            .on_action(cx.listener(move |s, _: &Expand, w, cx| {
                if on_list(s, w) {
                    s.expand_change(true, cx)
                } else {
                    cx.propagate()
                }
            }))
            .on_action(cx.listener(move |s, _: &Collapse, w, cx| {
                if on_list(s, w) {
                    s.expand_change(false, cx)
                } else {
                    cx.propagate()
                }
            }))
            .on_action(cx.listener(move |s, _: &StageAndNext, w, cx| {
                match s.changes.sel.clone().filter(|_| on_list(s, w)) {
                    Some(key) => s.stage_and_next(key, cx),
                    None => cx.propagate(),
                }
            }))
            .on_action(cx.listener(|s, _: &CommitChanges, _, cx| s.commit_changes(cx)))
            .child(self.commit_box(window, cx).inspect_as("commit box"))
            .child(
                div()
                    .id("changes-list")
                    .debug_selector(|| "changes-list".into())
                    .track_focus(&self.changes.focus)
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .children(note)
                    .child(rows)
                    .child(scrollbar("changes-bar", self.changes.list.clone()))
                    .inspect_as("changes list"),
            )
            .inspect_as("changes")
            .into_any_element()
    }
}
