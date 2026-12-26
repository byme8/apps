mod card;
mod chip;
mod field;
mod from_agent;
mod list;
pub mod sent;
pub mod target;

use gpui::{
    AnyElement, App, Context, Focusable, KeyBinding, MouseDownEvent, Pixels, Window, actions,
    canvas, prelude::*,
};

use super::pane::Pane;
use chip::Chip;
use field::Field;
use list::List;
use target::Target;

actions!(harness, [OpenCite]);

#[derive(Default)]
pub struct Cite {
    target: Option<Target>,
    chip: Chip,
    field: Option<Field>,
    list: List,
}

impl Cite {
    pub fn is_commented(&self, window: &Window, cx: &App) -> bool {
        let opened = self.field.as_ref().map(Field::comment);
        let mut comments = self.list.comments().chain(opened);
        comments.any(|comment| comment.read(cx).is_focused(window))
    }
}

pub fn bind_keys(cx: &mut App) {
    let chord = if cfg!(target_os = "macos") {
        "cmd-k"
    } else {
        "ctrl-k"
    };
    cx.bind_keys([KeyBinding::new(chord, OpenCite, None)]);
}

fn watch(target: &Target, cx: &App) -> AnyElement {
    let target = target.clone();
    let shown = target.bounds(cx);
    canvas(
        |_, _, _| (),
        move |_, (), window, cx| {
            if target.bounds(cx) != shown {
                window.request_animation_frame();
            }
        },
    )
    .absolute()
    .size_0()
    .into_any_element()
}

impl Pane {
    pub fn selection_changed(&mut self, changed: Target, cx: &mut Context<Self>) {
        let selected = changed.selected(cx);
        let current = match &mut self.sub_agent {
            Some(view) => &mut view.selected,
            None => &mut self.cite.target,
        };
        let is_current = current.as_ref().is_some_and(|target| target.is(&changed));
        match (selected, is_current) {
            (true, false) => {
                if let Some(old) = current.replace(changed) {
                    old.clear(cx);
                }
            }
            (false, true) => *current = None,
            (true, true) => {}
            (false, false) => return,
        }
        cx.notify();
    }

    pub fn cite_clicked(
        &mut self,
        e: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let target = self.cite.target.as_ref();
        let target = target.filter(|_| self.sub_agent.is_none());
        if target.is_some_and(|target| target.contains(e.position, cx)) {
            window.prevent_default();
            self.open_cite(window, cx);
        }
    }

    pub fn cite_layers(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let watched = self.cite.target.as_ref().map(|target| watch(target, cx));
        let above = if self.cite.field.is_some() {
            self.cite_field(window, cx)
        } else {
            self.cite_chip(cx)
        };
        watched.into_iter().chain(above).collect()
    }

    pub fn citations(
        &mut self,
        conversation: Option<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let draft = &self.composer.draft;
        self.cite.list.sync(draft, window, cx);
        self.cite.list.render(draft, conversation, window, cx)
    }

    pub(super) fn focus_message(&self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus_handle(cx), cx);
    }
}
