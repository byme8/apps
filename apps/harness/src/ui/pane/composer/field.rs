use gpui::{
    AnyElement, App, ClipboardEntry, ClipboardItem, Context, Entity, ExternalPaths, Focusable,
    Window, div, prelude::*,
};
use ui_kit_gpui::focus::FocusNext;
use ui_kit_gpui::text_field::{Cancel, Paste, Submit, TextField};
use ui_kit_gpui::text_field_multiline::{LineDown, LineUp};

use super::intake::Source;
use crate::thread::UNKNOWN_AGENT;
use crate::ui::pane::Pane;

const MAX_LINES: usize = 8;

pub fn placeholder(agent: &str) -> String {
    format!("Message {agent}")
}

pub fn create(text: String, cx: &mut App) -> Entity<TextField> {
    cx.new(|cx| {
        TextField::new(cx)
            .multiline(1, MAX_LINES)
            .submit_on_enter()
            .bare()
            .reading()
            .with_text(text)
            .with_label("Message")
            .with_placeholder(placeholder(UNKNOWN_AGENT))
    })
}

pub fn render(field: &Entity<TextField>, cx: &mut Context<Pane>) -> AnyElement {
    div()
        .w_full()
        .min_w_0()
        .capture_action(cx.listener(|pane, _: &LineUp, _, cx| pane.step_picker(-1, cx)))
        .capture_action(cx.listener(|pane, _: &LineDown, _, cx| pane.step_picker(1, cx)))
        .capture_action(cx.listener(|pane, _: &Cancel, _, cx| pane.cancel_picker(cx)))
        .capture_action(cx.listener(|pane, _: &Paste, window, cx| pane.paste(window, cx)))
        .capture_action(cx.listener(|pane, _: &FocusNext, window, cx| {
            pane.pick_selected(window, cx);
        }))
        .capture_action(cx.listener(|pane, _: &Submit, window, cx| pane.enter(window, cx)))
        .child(field.clone())
        .into_any_element()
}

fn copied(item: ClipboardItem) -> Vec<Source> {
    let mut paths = Vec::new();
    let mut pictures = Vec::new();
    let mut has_text = false;
    for entry in item.into_entries() {
        match entry {
            ClipboardEntry::ExternalPaths(files) => {
                paths.extend(files.paths().iter().cloned().map(Source::Path));
            }
            ClipboardEntry::Image(image) => pictures.push(Source::Bytes(image.bytes)),
            ClipboardEntry::String(_) => has_text = true,
        }
    }
    match (paths.is_empty(), has_text) {
        (false, _) => paths,
        (true, false) => pictures,
        (true, true) => Vec::new(),
    }
}

impl Pane {
    fn paste(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let sources = cx.read_from_clipboard().map(copied).unwrap_or_default();
        if !sources.is_empty() {
            cx.stop_propagation();
            self.attach(sources, window, cx);
        }
    }

    pub fn drop_files(
        &mut self,
        dropped: &ExternalPaths,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let sources = dropped.paths().iter().cloned().map(Source::Path).collect();
        self.attach(sources, window, cx);
        window.focus(&self.focus_handle(cx), cx);
    }

    fn enter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.pick_selected(window, cx) && self.composer.attachments.is_adding() {
            cx.stop_propagation();
            self.composer.attachments.wait_to_send(true);
        }
    }
}
