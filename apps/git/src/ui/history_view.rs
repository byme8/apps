use gpui::{AnyElement, ClickEvent, Context, Div, Window, div, list, prelude::*, px};
use ui_kit_gpui::chip::filter_chip;
use ui_kit_gpui::columns::empty_note;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::scrollbar::scrollbar;
use ui_kit_gpui::table::CELL_PAD_X;
use ui_kit_gpui::theme::{palette, space, text};
use ui_kit_gpui::widgets::{quiet_button, tip};

use super::changes::LeftMode;
use super::keys::{Collapse, Down, End, Expand, Home, Open, PageDown, PageUp, Up};
use super::shell::Shell;

fn note(message: String, color: gpui::Rgba) -> Div {
    div()
        .flex_none()
        .px(px(space::ROW_INSET_X + CELL_PAD_X))
        .py(px(space::ITEM_X))
        .text_size(px(text::SMALL))
        .text_color(color)
        .child(message)
}

impl Shell {
    fn history_header(&self, cx: &mut Context<Self>) -> Div {
        let scope = match &self.history.filter {
            Some(path) => filter_chip(
                "history-filter",
                path.clone(),
                format!("Only changes to {path}. Click to show every file."),
            )
            .on_click(
                cx.listener(|s, _: &ClickEvent, window, cx| s.clear_history_filter(window, cx)),
            )
            .into_any_element(),
            None => div()
                .pl(px(CELL_PAD_X))
                .text_color(palette().text_dim)
                .child("All files")
                .into_any_element(),
        };
        let reset = quiet_button("history-reset", "Reset...", self.can_reset_history())
            .hoverable_tooltip(tip(
                "Forget the recorded steps. Your files are not changed.",
            ))
            .when(self.can_reset_history(), |b| {
                b.on_click(
                    cx.listener(|s, _: &ClickEvent, window, cx| s.ask_reset_history(window, cx)),
                )
            });
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .gap(px(space::ITEM_X))
            .px(px(space::ROW_INSET_X))
            .py(px(space::ITEM_Y))
            .child(div().flex().flex_1().min_w_0().child(scope))
            .child(reset)
    }

    pub fn history_pane(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = palette();
        let list_state = self.history.list.clone();
        let rows = list(
            list_state.clone(),
            cx.processor(|shell: &mut Shell, i: usize, window, cx| {
                shell.history_row(i, window, cx)
            }),
        )
        .flex_1()
        .min_h_0();
        let error = self.recording_error().map(|e| {
            note(
                format!("Changes are not being recorded: {e}"),
                p.danger_text,
            )
        });
        let recorded = self.open_history().map(|h| h.steps.is_empty());
        let empty = match (recorded, &self.history.filter) {
            (None, _) if error.is_none() => Some(empty_note("Reading the working tree...")),
            (Some(_), Some(path)) if self.history.rows.is_empty() => {
                Some(note(format!("No changes to {path} yet."), p.text_dim))
            }
            (Some(true), None) => Some(note(
                "No changes yet. Edits made while this repository is open appear here.".into(),
                p.text_dim,
            )),
            _ => None,
        };
        let current = self.changes.mode == LeftMode::History;
        let on_list = |s: &Shell, w: &Window| {
            s.changes.mode == LeftMode::History && s.history.focus.is_focused(w)
        };
        macro_rules! key {
            ($action:ty, $run:expr) => {
                cx.listener(move |s: &mut Shell, _: &$action, w, cx| {
                    if on_list(s, w) {
                        $run(s, cx)
                    } else {
                        cx.propagate()
                    }
                })
            };
        }
        let rows = div()
            .track_focus(&self.history.focus.clone().tab_stop(current))
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .on_action(key!(Up, |s: &mut Shell, cx| s.history_step(-1, cx)))
            .on_action(key!(Down, |s: &mut Shell, cx| s.history_step(1, cx)))
            .on_action(key!(Home, |s: &mut Shell, cx| s.history_step(isize::MIN / 2, cx)))
            .on_action(key!(End, |s: &mut Shell, cx| s.history_step(isize::MAX / 2, cx)))
            .on_action(key!(PageUp, |s: &mut Shell, cx| s
                .history_step(-s.history_page(), cx)))
            .on_action(key!(PageDown, |s: &mut Shell, cx| s
                .history_step(s.history_page(), cx)))
            .on_action(key!(Expand, |s: &mut Shell, cx| s
                .open_history_row(Some(true), cx)))
            .on_action(key!(Collapse, |s: &mut Shell, cx| s
                .open_history_row(Some(false), cx)))
            .on_action(key!(Open, |s: &mut Shell, cx| s.open_history_row(None, cx)))
            .children(error)
            .children(empty)
            .child(rows)
            .child(scrollbar("history-bar", list_state));
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(p.sidebar)
            .child(self.history_header(cx).inspect_as("history header"))
            .child(rows)
            .into_any_element()
    }
}
