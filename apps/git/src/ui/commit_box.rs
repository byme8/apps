use gpui::{App, ClickEvent, Context, IntoElement, Window, div, prelude::*, px};
use ui_kit_gpui::glyph;
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::{primary_button, quiet_glyph_button, tip};

use super::key_label::{binding_label, with_key};
use super::keys::CommitChanges;
use super::shell::Shell;

pub fn message_placeholder(cx: &App) -> String {
    match binding_label(&CommitChanges, cx) {
        Some(key) => format!("Message ({key} to commit)"),
        None => "Message".into(),
    }
}

impl Shell {
    pub fn commit_box(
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
            with_key("Commit the staged changes", &CommitChanges, cx)
        };
        let placeholder = message_placeholder(cx);
        self.changes
            .summary
            .update(cx, |f, cx| f.set_placeholder(placeholder, cx));
        let fields = div()
            .id("commit-fields")
            .flex()
            .flex_col()
            .flex_initial()
            .min_h_0()
            .overflow_y_scroll()
            .gap(px(space::ITEM_Y))
            .p(px(space::ITEM_X))
            .pb(px(space::ITEM_Y))
            .child(div().flex_none().child(self.changes.summary.clone()))
            .child(div().flex().flex_none().child(disclosure))
            .when(shown, |d| {
                d.child(div().flex_none().child(self.changes.body.clone()))
            });
        let button = primary_button("commit", "Commit", p.accent, can)
            .justify_center()
            .hoverable_tooltip(tip(hint))
            .on_click(cx.listener(|shell, _: &ClickEvent, _, cx| shell.commit_changes(cx)));
        div()
            .flex()
            .flex_col()
            .flex_initial()
            .min_h_0()
            .child(fields)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .px(px(space::ITEM_X))
                    .pb(px(space::ITEM_X))
                    .child(button),
            )
    }
}
