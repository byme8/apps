use std::time::Instant;

use gpui::{Context, EventEmitter, ScrollHandle, SharedString, Window, div, prelude::*, px};
use ui_kit_gpui::dialog::{
    actions, backdrop, body, confirm_panel, fade_in, item_list_rows_scrolled, subtitle,
};
use ui_kit_gpui::dialog_focus::DialogFocus;
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::{button, labelled, primary_button};

const MAX_ROWS: usize = 8;

#[derive(Clone, Debug)]
pub struct Named {
    pub title: SharedString,
    pub folder: SharedString,
}

impl Named {
    fn line(&self) -> String {
        format!("{} — {}", self.title, self.folder)
    }
}

pub enum Asked {
    Quit(Vec<Named>),
    Remove {
        thread: Named,
        working: bool,
        unsent: bool,
    },
    CloseDraft,
}

impl Asked {
    fn title(&self) -> &'static str {
        match self {
            Asked::Quit(_) => "Quit Harness?",
            Asked::Remove { .. } => "Remove this thread?",
            Asked::CloseDraft => "Close this draft?",
        }
    }

    fn confirm(&self) -> &'static str {
        match self {
            Asked::Quit(_) => "Stop and quit",
            Asked::Remove { .. } => "Remove",
            Asked::CloseDraft => "Close draft",
        }
    }

    fn spelled(&self) -> String {
        let named = match self {
            Asked::Quit(threads) => threads.iter().map(Named::line).collect(),
            Asked::Remove { thread, .. } => vec![thread.line()],
            Asked::CloseDraft => Vec::new(),
        };
        let parts = std::iter::once(self.title().to_string()).chain(self.sentences());
        parts.chain(named).collect::<Vec<_>>().join("\n")
    }

    fn sentences(&self) -> Vec<String> {
        match self {
            Asked::Quit(_) => {
                vec!["These threads are still working. Quitting stops them.".into()]
            }
            Asked::CloseDraft => vec!["Its text is deleted.".into()],
            Asked::Remove {
                thread,
                working,
                unsent,
            } => {
                let stops = working
                    .then(|| format!("{} is still working. Removing stops it.", thread.title));
                let deletes = unsent
                    .then(|| "It holds text you have not sent. The text is deleted.".to_string());
                let erases = "Its conversation is erased for good.".to_string();
                stops.into_iter().chain(deletes).chain([erases]).collect()
            }
        }
    }
}

pub enum CloseDialogEvent {
    Confirmed,
    Cancelled,
}

pub struct CloseDialog {
    asked: Asked,
    focus: DialogFocus,
    text: ScrollHandle,
    rows: ScrollHandle,
    born: Instant,
    opened: Option<f64>,
}

impl EventEmitter<CloseDialogEvent> for CloseDialog {}

impl CloseDialog {
    pub fn new(asked: Asked, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut focus = DialogFocus::new(cx);
        focus.open(None, window, cx);
        Self {
            asked,
            focus,
            text: ScrollHandle::new(),
            rows: ScrollHandle::new(),
            born: Instant::now(),
            opened: None,
        }
    }

    fn finish(&mut self, event: CloseDialogEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.close(window, cx);
        cx.emit(event);
    }

    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.finish(CloseDialogEvent::Cancelled, window, cx);
    }
}

impl Render for CloseDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = self.born.elapsed().as_secs_f64();
        let alpha = fade_in(&mut self.opened, true, now, window);
        let (gap, color) = match &self.asked {
            Asked::Remove { .. } => (space::INSET_PAD, palette().text),
            Asked::Quit(_) | Asked::CloseDraft => (space::ITEM_X, palette().text_dim),
        };
        let sentences = div()
            .flex()
            .flex_col()
            .gap(px(space::ITEM_Y))
            .text_color(color)
            .children(self.asked.sentences());
        let cancel = labelled(button("close-dialog-cancel", "Cancel", true), "Cancel")
            .track_focus(self.focus.initial())
            .on_click(cx.listener(|dialog, _, window, cx| dialog.cancel(window, cx)));
        let label = self.asked.confirm();
        let fill = palette().danger;
        let confirm = labelled(
            primary_button("close-dialog-confirm", label, fill, true),
            label,
        )
        .on_click(cx.listener(|dialog, _, window, cx| {
            dialog.finish(CloseDialogEvent::Confirmed, window, cx);
        }));
        let named = match &self.asked {
            Asked::Remove { thread, .. } => Some(subtitle(thread.line())),
            Asked::Quit(_) | Asked::CloseDraft => None,
        };
        let working = match &self.asked {
            Asked::Quit(threads) => {
                let rows = threads.iter().map(|thread| (thread.line(), String::new()));
                Some(item_list_rows_scrolled(
                    "close-dialog-threads",
                    rows,
                    MAX_ROWS,
                    &self.rows,
                ))
            }
            Asked::Remove { .. } | Asked::CloseDraft => None,
        };
        let panel = confirm_panel("close-dialog", self.asked.title())
            .debug_selector(|| self.asked.spelled())
            .on_click(|_, _, cx| cx.stop_propagation())
            .children(named)
            .child(body("close-dialog-text", &self.text, sentences).mt(px(gap)))
            .children(working)
            .child(actions().child(cancel).child(confirm));
        let panel = self.focus.scope(
            panel,
            cx.listener(|dialog, _, window, cx| dialog.cancel(window, cx)),
        );
        backdrop("close-dialog-backdrop", alpha, panel)
            .on_click(cx.listener(|dialog, _, window, cx| dialog.cancel(window, cx)))
    }
}
