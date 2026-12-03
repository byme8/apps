use std::collections::HashSet;
use std::time::{Duration, Instant};

use gpui::{AnyElement, ClickEvent, Context, IntoElement, Window, div, list, prelude::*, px};
use ui_kit_gpui::columns::empty_note;
use ui_kit_gpui::scrollbar::scrollbar;
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::{primary_button, quiet_button, tip};

use super::changes::{ChangeRow, Group, LeftMode, RowKey};
use super::compare::BAR_HEIGHT;
use super::keys::{Collapse, CommitChanges, Down, End, Expand, Home, Open, StageAndNext, Up};
use super::layout::{fade_from_zero, fade_in};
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
    pub fn left_pane(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let body = match self.changes.mode {
            LeftMode::Branches => fade_in("left-branches", self.branch_pane(cx)),
            LeftMode::Changes => fade_in("left-changes", self.changes_pane(window, cx)),
        };
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(palette().panel)
            .child(self.mode_switch(cx))
            .child(div().flex_1().min_h_0().child(body))
            .into_any_element()
    }

    fn mode_switch(&mut self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let p = palette();
        let current = self.changes.mode;
        let n = self.work.total();
        let tab = |id: &'static str, label: String, mode: LeftMode, hint: &'static str| {
            quiet_button(id, label, true)
                .when(current == mode, |b| {
                    b.bg(p.select).text_color(p.text_strong)
                })
                .tooltip(tip(hint))
                .on_click(cx.listener(move |shell, _: &ClickEvent, window, cx| {
                    shell.set_left_mode(mode, window, cx)
                }))
        };
        let changes = if n == 0 {
            "Changes".to_string()
        } else {
            format!("Changes {n}")
        };
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(2.0))
            .h(px(BAR_HEIGHT))
            .px(px(space::ITEM_X))
            .border_b_1()
            .border_color(p.line)
            .child(tab(
                "mode-branches",
                "Branches".into(),
                LeftMode::Branches,
                "Branch tree",
            ))
            .child(tab(
                "mode-changes",
                changes,
                LeftMode::Changes,
                "Working tree changes: stage, discard and commit",
            ))
    }

    fn commit_box(&mut self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let p = palette();
        let can = self.can_commit(cx);
        let hint = if self.changes.staged_count() == 0 {
            "Stage a change to commit it"
        } else if !can && !self.busy() {
            "Write a commit message first"
        } else {
            "Commit the staged changes (Ctrl+Enter)"
        };
        div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(space::ITEM_Y))
            .p(px(space::ITEM_X))
            .border_b_1()
            .border_color(p.line)
            .child(self.changes.summary.clone())
            .child(self.changes.body.clone())
            .child(
                primary_button("commit", "Commit", p.accent, can)
                    .justify_center()
                    .tooltip(tip(hint))
                    .on_click(cx.listener(|shell, _: &ClickEvent, _, cx| shell.commit_changes(cx))),
            )
    }

    fn changes_pane(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        self.ensure_changes_diff(window, cx);
        let note = if !self.changes.loaded {
            Some(empty_note("Loading changes..."))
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
            .child(self.commit_box(cx))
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
                    .child(scrollbar("changes-bar", self.changes.list.clone())),
            )
            .into_any_element()
    }
}
