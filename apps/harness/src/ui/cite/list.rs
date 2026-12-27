use gpui::{
    AnyElement, Context, Entity, Pixels, Role, ScrollHandle, SharedString, Subscription, Window,
    div, prelude::*, px,
};
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};
use ui_kit_gpui::theme::{palette, space, text};
use ui_kit_gpui::widgets::{icon_button, labelled, labelled_as, tip};
use ui_kit_gpui::{dialog, glyph, scrollbar};

use super::card::{card, comment_frame};
use crate::thread::citation::{Draft, Drafted};
use crate::ui::pane::Pane;

const MAX_LINES: usize = 6;
const LEAST_HEIGHT: f32 = 64.0;
const STEADY: f32 = 1.0;
const BUTTON_INSET: f32 = space::ITEM_Y - (space::CONTROL_HEIGHT - text::LINE_SMALL) / 2.0;

struct Comment {
    id: u64,
    field: Entity<TextField>,
    _events: Subscription,
}

impl Comment {
    fn new(drafted: &Drafted, window: &Window, cx: &mut Context<Pane>) -> Self {
        let id = drafted.id;
        let field = cx.new(|cx| {
            TextField::new(cx)
                .multiline(1, MAX_LINES)
                .submit_on_enter()
                .bare()
                .with_text(drafted.citation.comment.clone())
                .with_label(format!("Comment on {}", drafted.citation.source.label()))
                .with_placeholder("Add a comment")
        });
        let events =
            cx.subscribe_in(
                &field,
                window,
                move |pane, field, event, window, cx| match event {
                    TextFieldEvent::Changed => {
                        let comment = field.read(cx).text().to_string();
                        pane.composer.draft.set_comment(id, &comment);
                        pane.unsent_changed(cx);
                    }
                    TextFieldEvent::Submit | TextFieldEvent::Cancel => {
                        pane.focus_message(window, cx)
                    }
                },
            );
        Self {
            id,
            field,
            _events: events,
        }
    }
}

#[derive(Default)]
pub struct List {
    comments: Vec<Comment>,
    scroll: ScrollHandle,
    height: Pixels,
}

impl List {
    pub fn comments(&self) -> impl Iterator<Item = &Entity<TextField>> {
        self.comments.iter().map(|comment| &comment.field)
    }

    pub fn show_end(&self) {
        self.scroll.scroll_to_bottom();
    }

    pub fn sync(&mut self, draft: &Draft, window: &Window, cx: &mut Context<Pane>) {
        let mut old = std::mem::take(&mut self.comments);
        for drafted in draft.citations() {
            let kept = old.iter().position(|comment| comment.id == drafted.id);
            self.comments.push(match kept {
                Some(at) => old.swap_remove(at),
                None => Comment::new(drafted, window, cx),
            });
        }
        if draft.is_empty() {
            self.scroll = ScrollHandle::new();
        }
    }

    fn max_height(&mut self, conversation: Option<Pixels>, window: &Window) -> Pixels {
        let shared = match conversation {
            Some(height) => height + self.scroll.bounds().size.height,
            None => window.viewport_size().height / 2.0,
        };
        let height = (shared / 2.0).max(px(LEAST_HEIGHT));
        if (height - self.height).abs() > px(STEADY) {
            self.height = height;
            window.request_animation_frame();
        }
        self.height
    }

    pub fn render(
        &mut self,
        draft: &Draft,
        conversation: Option<Pixels>,
        window: &Window,
        cx: &mut Context<Pane>,
    ) -> Option<AnyElement> {
        if draft.is_empty() {
            return None;
        }
        let height = self.max_height(conversation, window);
        let scrolls = self.scroll.max_offset().y > px(0.0);
        let cards: Vec<AnyElement> = draft
            .citations()
            .iter()
            .zip(&self.comments)
            .enumerate()
            .map(|(at, (drafted, comment))| editable(at + 1, drafted, &comment.field, window, cx))
            .collect();
        let cards = labelled_as(div().id("citation-cards"), Role::Group, "Citations")
            .flex_none()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(space::ITEM_X))
            .when(scrolls, |d| d.pr(px(scrollbar::HIT_WIDTH)))
            .children(cards);
        let list = dialog::body("citations", &self.scroll, cards)
            .w_full()
            .max_h(height);
        Some(list.into_any_element())
    }
}

fn editable(
    number: usize,
    drafted: &Drafted,
    field: &Entity<TextField>,
    window: &Window,
    cx: &mut Context<Pane>,
) -> AnyElement {
    let p = palette();
    let id = drafted.id;
    let typing = field.read(cx).is_focused(window);
    let comment = comment_frame(field.clone())
        .map(|frame| {
            if typing {
                frame.border_color(p.primary)
            } else {
                frame.hover(move |s| s.border_color(p.control_line))
            }
        })
        .into_any_element();
    let remove = icon_button(("citation-remove", id), glyph::X, None, true);
    let remove = labelled(remove, format!("Remove citation {number}"))
        .absolute()
        .top(px(BUTTON_INSET))
        .right(px(BUTTON_INSET))
        .tooltip(tip("Remove"))
        .on_click(cx.listener(move |pane, _, window, cx| {
            pane.composer.draft.remove(id);
            pane.focus_message(window, cx);
            pane.unsent_changed(cx);
        }));
    let key = SharedString::from(format!("citation-{id}"));
    let quote = SharedString::from(drafted.citation.quote.clone());
    card(key, number, &drafted.citation, quote, Some(comment), cx)
        .child(remove)
        .into_any_element()
}
