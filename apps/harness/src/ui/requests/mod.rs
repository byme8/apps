mod asked;
mod choices;
mod focus;
mod head;
mod panel;
mod permission;
mod question;
mod steps;

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Context, Entity, FocusHandle, Focusable, IntoElement, Pixels, ScrollHandle,
    Task, Window, canvas, point, prelude::*, px,
};
use ui_kit_gpui::text_field::TextField;

use super::cards::tool_body::{Home, ToolBody};
use super::pane::Pane;
use crate::thread::Thread;
use asked::{Ask, Open};
pub use focus::Message;
use question::Questions;

const SHORT_PANE: f32 = 340.0;

pub struct RequestPanel {
    pub panel: AnyElement,
    pub answering: Option<Answering>,
    pub is_unfolded: bool,
}

pub struct Answering {
    pub field: Entity<TextField>,
    pub action: &'static str,
    pub ready: bool,
    pub goes_back: bool,
}

enum Parts {
    Permission(ToolBody),
    Questions(Questions),
}

struct View {
    id: u64,
    parts: Parts,
}

impl View {
    fn new(open: &Open, window: &Window, cx: &mut Context<Pane>) -> Self {
        let parts = match open.ask {
            Ask::Permission(_) => Parts::Permission(ToolBody::new(Home::Panel, open.tool, cx)),
            Ask::Questions(asking) => Parts::Questions(Questions::new(asking, window, cx)),
        };
        Self {
            id: open.id(),
            parts,
        }
    }

    fn refresh(&mut self, open: &Open, cx: &mut Context<Pane>) {
        if let Parts::Permission(body) = &mut self.parts {
            body.refresh(open.tool, cx);
        }
    }

    fn questions(&self) -> Option<&Questions> {
        match &self.parts {
            Parts::Questions(questions) => Some(questions),
            Parts::Permission(_) => None,
        }
    }
}

#[derive(Default)]
pub struct Requests {
    views: Vec<View>,
    shown: Option<u64>,
    folded: bool,
    takes_focus: bool,
    answering: Option<FocusHandle>,
    citations: usize,
    moving: Option<Task<()>>,
    scroll: ScrollHandle,
    room: Rc<Cell<Pixels>>,
}

impl Requests {
    pub fn sync(
        &mut self,
        thread: &Thread,
        message: &Message,
        window: &mut Window,
        cx: &mut Context<Pane>,
    ) {
        let open = asked::of(thread);
        let place = self.shown_at();
        let mut old = std::mem::take(&mut self.views);
        for open in &open {
            let kept = old.iter().position(|view| view.id == open.id());
            let mut view = match kept {
                Some(at) => old.swap_remove(at),
                None => View::new(open, window, cx),
            };
            view.refresh(open, cx);
            self.views.push(view);
        }
        if self.shown_at().is_none() {
            let last = self.views.len().saturating_sub(1);
            let next = self.views.get(place.unwrap_or(0).min(last));
            self.shown = next.map(|view| view.id);
            self.turned();
            self.folded = self.shows_questions() && message.is_being_typed;
        }
        self.settle_focus(message, window, cx);
    }

    fn shown_at(&self) -> Option<usize> {
        let shown = self.shown?;
        self.views.iter().position(|view| view.id == shown)
    }

    fn view(&self) -> Option<&View> {
        self.views.get(self.shown_at()?)
    }

    fn view_mut(&mut self) -> Option<&mut View> {
        let at = self.shown_at()?;
        self.views.get_mut(at)
    }

    fn shows_questions(&self) -> bool {
        self.view().is_some_and(|view| view.questions().is_some())
    }

    fn turned(&mut self) {
        self.moving = None;
        self.scroll.set_offset(point(px(0.0), px(0.0)));
    }

    fn answer_field(&self) -> Option<&Entity<TextField>> {
        let view = self.view().filter(|_| !self.folded)?;
        view.questions()?.field()
    }

    pub fn focus_handle(&self, cx: &App) -> Option<FocusHandle> {
        self.answer_field().map(|field| field.focus_handle(cx))
    }

    pub fn selected_text(&self, cx: &App) -> Option<String> {
        self.views.iter().find_map(|view| match &view.parts {
            Parts::Permission(body) => body.selected_text(cx),
            Parts::Questions(_) => None,
        })
    }

    pub fn is_short(&self) -> bool {
        let room = self.room.get();
        room > px(0.0) && room <= px(SHORT_PANE)
    }

    pub fn measure(&self) -> impl IntoElement + use<> {
        let room = self.room.clone();
        canvas(
            move |bounds, window, _| {
                if room.replace(bounds.size.height) != bounds.size.height {
                    window.request_animation_frame();
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0()
    }
}
