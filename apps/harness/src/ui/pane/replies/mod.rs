use gpui::{AnyElement, ClipboardItem, Context, Entity, Task, div, prelude::*, px};
use ui_kit_gpui::copy_button::{COPIED_FOR, copy_button};
use ui_kit_gpui::markdown_select::MarkdownText;
use ui_kit_gpui::widgets::ICON_BUTTON_WIDTH;

use super::Pane;
use super::conversation::Conversation;
use super::sub_agent::source::Source;
use crate::thread::transcript::{Content, Entry, Speaker};

const TEXT_INSET: f32 = 4.0;
const BUTTON_ABOVE: f32 = 4.0;
const GLYPH_INSET: f32 = (ICON_BUTTON_WIDTH - 15.0) / 2.0;

pub(super) struct Copied {
    key: u64,
    _forget: Task<()>,
}

fn ends_of_turns(entries: &[Entry], is_working: bool) -> Vec<bool> {
    let mut ends = vec![false; entries.len()];
    let mut is_wanted = !is_working;
    for (at, entry) in entries.iter().enumerate().rev() {
        let Content::Text(text) = &entry.content else {
            continue;
        };
        match text.speaker {
            Speaker::User if !text.is_steered => is_wanted = true,
            Speaker::Agent => ends[at] = std::mem::take(&mut is_wanted),
            _ => {}
        }
    }
    ends
}

impl Conversation {
    pub(super) fn mark_answers(&mut self, source: &Source) {
        let ends = ends_of_turns(source.entries, source.is_working);
        for (at, (row, ends_turn)) in self.rows.iter_mut().zip(ends).enumerate() {
            if row.ends_turn != ends_turn {
                row.ends_turn = ends_turn;
                self.list.remeasure_items(at..at + 1);
            }
        }
    }

    pub(super) fn was_copied(&self, key: u64) -> bool {
        self.copied.as_ref().is_some_and(|copied| copied.key == key)
    }
}

impl Pane {
    fn copy_reply(&mut self, key: u64, cx: &mut Context<Self>) {
        let entries = match self.thread.opened_sub_agent() {
            Some(run) if self.sub_agent.is_some() => run.entries(),
            _ => self.thread.transcript().entries(),
        };
        let reply = entries.iter().find(|entry| entry.key == key);
        let Some(Content::Text(text)) = reply.map(|entry| &entry.content) else {
            return;
        };
        let text = text.text.trim().to_string();
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        let forget = cx.spawn(async move |pane, cx| {
            cx.background_executor().timer(COPIED_FOR).await;
            let _ = pane.update(cx, |pane, cx| {
                pane.drawn_conversation().copied = None;
                cx.notify();
            });
        });
        self.drawn_conversation().copied = Some(Copied {
            key,
            _forget: forget,
        });
        cx.notify();
    }
}

pub(super) fn render(
    text: Entity<MarkdownText>,
    key: u64,
    copied: Option<bool>,
    cx: &mut Context<Pane>,
) -> AnyElement {
    let button = copied.map(|is_copied| {
        let id = ("copy-reply", key);
        let button = copy_button(id, "Copy the response", is_copied)
            .on_click(cx.listener(move |pane, _, _, cx| pane.copy_reply(key, cx)));
        div()
            .flex()
            .pt(px(BUTTON_ABOVE))
            .ml(px(-GLYPH_INSET))
            .child(button)
    });
    div()
        .w_full()
        .min_w_0()
        .px(px(TEXT_INSET))
        .child(text)
        .children(button)
        .into_any_element()
}
