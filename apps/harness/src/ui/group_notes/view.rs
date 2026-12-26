use gpui::{Context, Div, Window, div, prelude::*, px};
use ui_kit_gpui::dialog::{actions, backdrop, body, confirm_panel, fade_in, subtitle};
use ui_kit_gpui::scrollbar::scrollbar;
use ui_kit_gpui::theme::{palette, radius, space, text};
use ui_kit_gpui::widgets::{button, labelled, primary_button, tip};

use super::{KEY_CONTEXT, NotesEditor, NotesEvent, SaveNotes, Theirs};
use crate::store::groups::NOTES_LIMIT;
use crate::thread::context::note::grouped;

const WIDTH: f32 = 640.0;
const COUNTED_FROM: usize = 15_000;
const THEIRS_MAX: f32 = 160.0;
const ABOUT: &str = "Every thread in this group gets them with its next message.";
const GONE: &str = "This group is not there any more. Copy the text if you still need it.";
const UNSAVED: &str = "Your changes are not saved.";
const SAVE_TIP: &str = if cfg!(target_os = "macos") {
    "Save (Cmd+Enter)"
} else {
    "Save (Ctrl+Enter)"
};

fn their_text(theirs: &Theirs) -> Option<Div> {
    let text = theirs.text.clone()?;
    let rows = div()
        .id("group-notes-theirs")
        .max_h(px(THEIRS_MAX))
        .overflow_y_scroll()
        .track_scroll(&theirs.scroll)
        .px(px(space::INSET_PAD))
        .py(px(space::INSET_PAD_Y))
        .child(text);
    let inset = div()
        .relative()
        .rounded(px(radius::INSET))
        .border_1()
        .border_color(palette().line)
        .bg(palette().panel)
        .child(rows)
        .child(scrollbar("group-notes-theirs-bar", theirs.scroll.clone()));
    Some(inset)
}

impl NotesEditor {
    fn conflict(&self, theirs: &Theirs, cx: &mut Context<Self>) -> Div {
        let use_theirs = labelled(
            button("group-notes-use-theirs", "Use theirs", true),
            "Use theirs",
        )
        .on_click(cx.listener(|editor, _, window, cx| {
            editor.use_theirs(cx);
            editor.focus_field(window, cx);
        }));
        let keep_mine = labelled(
            button("group-notes-keep-mine", "Keep mine", true),
            "Keep mine",
        )
        .on_click(cx.listener(|editor, _, window, cx| {
            editor.keep_mine(cx);
            editor.focus_field(window, cx);
        }));
        div()
            .flex()
            .flex_col()
            .flex_none()
            .gap(px(space::ITEM_X))
            .mb(px(space::INSET_PAD))
            .child(theirs.sentence.clone())
            .children(their_text(theirs))
            .child(
                div()
                    .flex()
                    .gap(px(space::ITEM_X))
                    .child(use_theirs)
                    .child(keep_mine),
            )
    }

    fn count(&self) -> Option<Div> {
        if self.length < COUNTED_FROM {
            return None;
        }
        let p = palette();
        let count = format!(
            "{} of {} characters",
            grouped(self.length),
            grouped(NOTES_LIMIT)
        );
        let (shown, color) = if self.length > NOTES_LIMIT {
            (
                format!("{count}. Shorten the text to save it."),
                p.danger_text,
            )
        } else {
            (count, p.text_dim)
        };
        let count = div()
            .flex()
            .flex_none()
            .justify_end()
            .mt(px(space::ITEM_Y))
            .text_size(px(text::SMALL))
            .line_height(px(text::LINE_SMALL))
            .text_color(color)
            .child(shown);
        Some(count)
    }

    fn foot(&self, cx: &mut Context<Self>) -> Div {
        if self.is_leaving {
            let keep = labelled(
                button("group-notes-keep-editing", "Keep editing", true),
                "Keep editing",
            )
            .track_focus(self.focus.initial())
            .on_click(cx.listener(|editor, _, window, cx| editor.keep_editing(window, cx)));
            let fill = palette().danger;
            let discard = labelled(
                primary_button("group-notes-discard", "Discard", fill, true),
                "Discard",
            )
            .on_click(cx.listener(|_, _, _, cx| cx.emit(NotesEvent::Closed)));
            let unsaved = div().flex_1().min_w_0().child(UNSAVED);
            return actions()
                .items_center()
                .child(unsaved)
                .child(keep)
                .child(discard);
        }
        let cancel = labelled(button("group-notes-cancel", "Cancel", true), "Cancel")
            .on_click(cx.listener(|editor, _, window, cx| editor.cancel(window, cx)));
        let can_save = self.can_save();
        let fill = palette().accent;
        let save = labelled(
            primary_button("group-notes-save", "Save", fill, can_save),
            "Save",
        )
        .tooltip(tip(SAVE_TIP))
        .when(can_save, |save| {
            save.on_click(cx.listener(|editor, _, _, cx| editor.save(cx)))
        });
        actions().child(cancel).child(save)
    }
}

impl Render for NotesEditor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = self.born.elapsed().as_secs_f64();
        let alpha = fade_in(&mut self.opened, true, now, window);
        let theirs = self.theirs.as_ref();
        let conflict = theirs.map(|theirs| self.conflict(theirs, cx));
        let gone = self.is_gone.then(|| {
            div()
                .flex_none()
                .mb(px(space::INSET_PAD))
                .text_color(palette().danger_text)
                .child(GONE)
        });
        let content = div()
            .flex()
            .flex_col()
            .flex_none()
            .children(gone)
            .children(conflict)
            .child(self.field.clone())
            .children(self.count());
        let title = format!("Notes of \u{201C}{}\u{201D}", self.present.name);
        let panel = confirm_panel("group-notes", title)
            .w(px(WIDTH))
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(subtitle(ABOUT))
            .child(body("group-notes-body", &self.scroll, content).mt(px(space::INSET_PAD)))
            .child(self.foot(cx));
        let panel = self.focus.scope(
            panel,
            cx.listener(|editor, _, window, cx| editor.cancel(window, cx)),
        );
        backdrop("group-notes-backdrop", alpha, panel)
            .key_context(KEY_CONTEXT)
            .on_action(cx.listener(|editor, _: &SaveNotes, _, cx| editor.save(cx)))
            .on_click(cx.listener(|editor, _, window, cx| {
                if !editor.is_leaving {
                    editor.cancel(window, cx);
                }
            }))
    }
}
