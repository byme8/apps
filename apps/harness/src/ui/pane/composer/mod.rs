mod attachments;
mod command_picker;
mod field;
mod file_picker;
mod image_strip;
mod intake;
mod picker;
mod picker_view;
pub mod queue_list;
mod send_button;
mod status;
pub mod surface;

use gpui::{
    AnyElement, App, Context, Div, Entity, FocusHandle, Focusable, Subscription, Window, div,
    prelude::*, px,
};
use ui_kit_gpui::text_field::TextField;
use ui_kit_gpui::theme::{palette, space, text};

use super::Pane;
use crate::thread::citation::Draft;
use crate::thread::message::{ImageFile, Message};
use crate::thread::unsent::Unsent;
use crate::thread::{Thread, cited_message};
use crate::ui::requests::{Answering, RequestPanel};
use attachments::Attachments;
use picker::Picker;
use queue_list::QueueList;
use send_button::Filled;

const IMAGES_LIFT: f32 = 4.0;

fn answer_box(
    answering: &Answering,
    thread: &Thread,
    is_short: bool,
    cx: &mut Context<Pane>,
) -> Div {
    let handle = answering.field.focus_handle(cx);
    let actions = send_button::render_answer(answering, thread, cx);
    let field = answering.field.clone();
    surface::message_box()
        .child(surface::typing_area(handle, field, is_short))
        .child(surface::foot(None, actions))
}

pub struct Parts {
    pub citations: Option<AnyElement>,
    pub options: Option<AnyElement>,
    pub request: Option<RequestPanel>,
    pub is_short: bool,
    pub can_send: bool,
    pub refusal: Option<String>,
}

pub struct Composer {
    field: Entity<TextField>,
    pub draft: Draft,
    queue_list: Entity<QueueList>,
    attachments: Attachments,
    picker: Picker,
    _typing: Subscription,
}

impl Composer {
    pub fn new(unsent: Unsent, window: &mut Window, cx: &mut Context<Pane>) -> Self {
        let mut picker = Picker::default();
        picker.forget(&unsent.text);
        let field = field::create(unsent.text, cx);
        let typing = cx.observe(&field, |pane, _, cx| pane.follow_caret(cx));
        let mut draft = Draft::default();
        draft.give_back(unsent.citations);
        Self {
            field,
            draft,
            queue_list: cx.new(|cx| QueueList::new(window, cx)),
            attachments: Attachments::new(unsent.images),
            picker,
            _typing: typing,
        }
    }

    pub fn address(&self, agent: &str, cx: &mut App) {
        self.field.update(cx, |field, cx| {
            field.set_placeholder(field::placeholder(agent), cx)
        });
    }

    pub fn field(&self) -> &Entity<TextField> {
        &self.field
    }

    pub fn queue_list(&self) -> &Entity<QueueList> {
        &self.queue_list
    }

    pub fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.field.focus_handle(cx)
    }

    fn text(&self, cx: &App) -> String {
        self.field.read(cx).text().to_string()
    }

    pub fn is_blank(&self, cx: &App) -> bool {
        let has_text = !self.field.read(cx).text().trim().is_empty();
        let has_parts = !self.draft.is_empty() || !self.attachments.is_empty();
        self.attachments.is_adding() || !(has_text || has_parts)
    }

    pub fn unsent(&self, cx: &App) -> Unsent {
        let citations = self.draft.citations().iter();
        Unsent {
            text: self.text(cx),
            citations: citations.map(|drafted| drafted.citation.clone()).collect(),
            images: self.attachments.files(),
            ..Unsent::default()
        }
    }

    pub fn pictures(&self) -> Vec<ImageFile> {
        self.attachments.files()
    }

    pub fn holds(&self, message: &Message, cx: &App) -> bool {
        let files = self.attachments.files();
        let text = self.draft.message(&self.text(cx));
        message.has_lines_in(&text) && message.images.iter().all(|file| files.contains(file))
    }

    pub fn has_text(&self, cx: &App) -> bool {
        !self.field.read(cx).text().is_empty()
    }

    pub fn take(&mut self, cx: &mut App) -> Message {
        let message = Message {
            text: self.draft.message(&self.text(cx)),
            images: self.attachments.take(),
        };
        self.draft.clear();
        self.set_text(String::new(), cx);
        message
    }

    pub fn give_back(&mut self, message: Message, cx: &mut App) {
        let Message { text, images } = message;
        let parsed = cited_message::parse(&text);
        let (citations, text) = parsed.unwrap_or_else(|| (Vec::new(), text));
        self.draft.give_back(citations);
        self.attachments.give_back(images);
        if text.is_empty() {
            return;
        }
        let typed = self.text(cx);
        let text = if typed.trim().is_empty() {
            text
        } else {
            format!("{text}\n{typed}")
        };
        self.set_text(text, cx);
    }

    fn set_text(&mut self, text: String, cx: &mut App) {
        self.picker.forget(&text);
        self.field.update(cx, |field, cx| field.set_text(text, cx));
    }

    pub fn refresh(&mut self, thread: &Thread) {
        self.picker.refresh_commands(thread.commands());
    }

    fn hint(&self, thread: &Thread, cx: &App) -> Option<AnyElement> {
        let typed = self.field.read(cx).text();
        let hint = command_picker::hint(typed, thread.commands())?;
        let line = div()
            .text_size(px(text::SMALL))
            .line_height(px(text::LINE_SMALL))
            .text_color(palette().text_dim)
            .child(hint);
        Some(line.into_any_element())
    }

    pub fn render(
        &self,
        thread: &Thread,
        mut parts: Parts,
        window: &Window,
        cx: &mut Context<Pane>,
    ) -> AnyElement {
        let is_short = parts.is_short;
        let request = parts.request.take();
        let is_tight = is_short && request.as_ref().is_some_and(|request| request.is_unfolded);
        let queue = thread.queue();
        let has_queue = queue.messages().next().is_some();
        let shows_queue = has_queue && (!is_tight || queue.editing().is_some());
        let (panel, answering) = match request {
            Some(request) => (Some(request.panel), request.answering),
            None => (None, None),
        };
        let message_box = match answering {
            Some(answering) => answer_box(&answering, thread, is_short, cx),
            None => self.message_box(thread, parts, window, cx),
        };
        surface::column()
            .when(shows_queue, |column| column.child(self.queue_list.clone()))
            .children(panel.map(surface::attached))
            .child(message_box)
            .when(!is_tight, |column| column.child(status::render(thread, cx)))
            .into_any_element()
    }

    fn message_box(
        &self,
        thread: &Thread,
        parts: Parts,
        window: &Window,
        cx: &mut Context<Pane>,
    ) -> Div {
        let is_typing = self.field.read(cx).is_focused(window);
        let picker = is_typing.then(|| self.picker.render(window, cx)).flatten();
        let citations = parts
            .citations
            .map(|cards| surface::above_field(cards).p(px(space::INSET_PAD)).pb_0());
        let refusal = parts.refusal.as_deref();
        let images = self.attachments.render(refusal, window, cx);
        let images = images.map(|images| {
            surface::above_field(images)
                .p(px(surface::FIELD_PAD_X))
                .pb_0()
                .mb(px(-IMAGES_LIFT))
        });
        let typed = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(space::ITEM_Y))
            .child(field::render(&self.field, cx))
            .children(self.hint(thread, cx));
        let filled = Filled {
            is_blank: self.is_blank(cx),
            is_refused: refusal.is_some(),
        };
        let actions = send_button::render(thread, parts.can_send, &filled, cx);
        surface::message_box()
            .children(citations)
            .children(images)
            .child(surface::typing_area(
                self.focus_handle(cx),
                typed,
                parts.is_short,
            ))
            .child(surface::foot(parts.options, actions))
            .children(picker)
    }
}
