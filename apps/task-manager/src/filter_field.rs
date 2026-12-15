use gpui::{Context, Entity, IntoElement, Window, div, prelude::*, px};
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};
use ui_kit_gpui::widgets::tip;

use crate::keys::{ClearFilter, FILTER_CONTEXT, FilterToTable, FocusFilter};
use crate::shell::Shell;

pub const PLACEHOLDER: &str = "Filter processes";
const WIDTH: f32 = 240.0;
const MIN_WIDTH: f32 = 140.0;

impl Shell {
    pub fn filter_field(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div()
            .id("filter")
            .occlude()
            .key_context(FILTER_CONTEXT)
            .on_action(
                cx.listener(|shell, _: &FilterToTable, window, cx| shell.focus_table(window, cx)),
            )
            .hoverable_tooltip(tip("Filter by name, PID or command line  Ctrl+F"))
            .flex_shrink(1.0)
            .w(px(WIDTH))
            .min_w(px(MIN_WIDTH))
            .child(self.filter.clone())
    }

    pub fn on_filter_event(
        &mut self,
        _: &Entity<TextField>,
        e: &TextFieldEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match e {
            TextFieldEvent::Changed => {
                let text = self.filter.read(cx).text().to_owned();
                self.apply_filter(&text, cx);
            }
            TextFieldEvent::Submit => self.focus_table(window, cx),
            TextFieldEvent::Cancel => {
                self.clear_filter(cx);
                self.focus_table(window, cx);
            }
        }
    }

    fn apply_filter(&mut self, text: &str, cx: &mut Context<Self>) {
        if self.model.set_filter(text) {
            self.event = None;
            self.reveal_selection();
        }
        cx.notify();
    }

    fn clear_filter(&mut self, cx: &mut Context<Self>) {
        self.filter.update(cx, |f, cx| f.set_text("", cx));
        self.apply_filter("", cx);
    }

    pub(crate) fn modal_open(&self) -> bool {
        self.dialog.is_some() || self.confirm.is_some() || self.ending.is_some()
    }

    pub fn on_focus_filter(
        &mut self,
        _: &FocusFilter,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.modal_open() || self.performance_shown() {
            return;
        }
        self.menu = None;
        self.filter.update(cx, |f, cx| {
            f.focus(window, cx);
            f.select_all(cx);
        });
        cx.notify();
    }

    pub fn on_clear_filter(
        &mut self,
        _: &ClearFilter,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.keys_live(window) && !self.filter.read(cx).text().is_empty() {
            self.clear_filter(cx);
        }
    }

    pub fn filter_status(&self) -> Option<String> {
        (self.model.filter_active() && !self.performance_shown()).then(|| {
            format!(
                "Showing {} of {}.",
                self.model.filter_count(),
                crate::format::count(self.model.tree.nodes.len())
            )
        })
    }
}
