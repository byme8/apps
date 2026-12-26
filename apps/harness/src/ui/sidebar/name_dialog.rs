use std::time::Instant;

use gpui::{
    App, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, SharedString, Subscription,
    Window, anchored, deferred, div, point, prelude::*, px,
};
use ui_kit_gpui::dialog::{actions, backdrop, confirm_panel, fade_in};
use ui_kit_gpui::dialog_focus::DialogFocus;
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};
use ui_kit_gpui::theme::{self, palette, space, text};
use ui_kit_gpui::widgets::{button, labelled, primary_button};

use super::model::{NO_NAME, given_name};
use crate::store::groups::{NameProblem, checked_name};
use crate::store::record::GroupId;
use crate::thread::ThreadId;
use crate::ui::new_thread::OpenNewThread;
use crate::ui::shell::narrow::ShowThreads;
use crate::ui::shell::walking::{EarlierThread, NextThread, PreviousThread};

const WIDTH: f32 = 440.0;
const CAPTION_GAP: f32 = 4.0;

#[derive(Clone, Copy)]
pub(super) enum Naming {
    New(Option<ThreadId>),
    Rename(GroupId),
    Thread(ThreadId),
}

impl Naming {
    fn title(self) -> &'static str {
        match self {
            Naming::New(_) => "New group",
            Naming::Rename(_) => "Rename group",
            Naming::Thread(_) => "Rename thread",
        }
    }

    fn confirm(self) -> &'static str {
        match self {
            Naming::New(_) => "Create",
            Naming::Rename(_) | Naming::Thread(_) => "Rename",
        }
    }
}

pub(super) enum NameDialogEvent {
    Named(String),
    Cancelled,
}

pub(super) struct NameDialog {
    naming: Naming,
    others: Vec<SharedString>,
    before: String,
    field: Entity<TextField>,
    problem: Option<SharedString>,
    area: FocusHandle,
    focus: DialogFocus,
    born: Instant,
    opened: Option<f64>,
    _field_events: Subscription,
}

impl EventEmitter<NameDialogEvent> for NameDialog {}

impl NameDialog {
    pub(super) fn new(
        naming: Naming,
        name: SharedString,
        others: Vec<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let field = cx.new(|cx| TextField::new(cx).with_label("Name").with_text(name));
        field.update(cx, |field, cx| field.select_all(cx));
        let events = cx.subscribe_in(&field, window, Self::field_event);
        let mut focus = DialogFocus::new(cx);
        let first = field.focus_handle(cx);
        focus.open(Some(&first), window, cx);
        Self {
            naming,
            others,
            before: field.read(cx).text().to_string(),
            field,
            problem: None,
            area: cx.focus_handle(),
            focus,
            born: Instant::now(),
            opened: None,
            _field_events: events,
        }
    }

    fn field_event(
        &mut self,
        _: &Entity<TextField>,
        event: &TextFieldEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            TextFieldEvent::Changed => {
                self.problem = None;
                cx.notify();
            }
            TextFieldEvent::Submit => self.submit(window, cx),
            TextFieldEvent::Cancel => self.cancel(window, cx),
        }
    }

    fn checked(&self, typed: &str) -> Result<String, SharedString> {
        if matches!(self.naming, Naming::Thread(_)) {
            if typed == self.before && !typed.trim().is_empty() {
                return Ok(self.before.clone());
            }
            return given_name(typed).map_err(SharedString::from);
        }
        let others = self.others.iter().map(|other| other.as_ref());
        checked_name(typed, others).map_err(|problem| match problem {
            NameProblem::Empty => NO_NAME.into(),
            NameProblem::Taken => {
                format!("There is already a group called {}.", typed.trim()).into()
            }
        })
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let checked = self.checked(self.field.read(cx).text());
        let problem = match checked {
            Ok(name) => return self.finish(NameDialogEvent::Named(name), window, cx),
            Err(problem) => problem,
        };
        self.problem = Some(problem);
        let field = self.field.focus_handle(cx);
        window.focus(&field, cx);
        cx.notify();
    }

    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.finish(NameDialogEvent::Cancelled, window, cx);
    }

    fn finish(&mut self, event: NameDialogEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.close(window, cx);
        cx.emit(event);
    }

    pub(super) fn has_keys(&self, window: &Window, cx: &App) -> bool {
        self.area.contains_focused(window, cx)
    }

    fn give_way(&self, window: &Window, cx: &mut Context<Self>) {
        let is_elsewhere = window.focused(cx).is_some_and(|focused| {
            focused.is_rendered(window) && !self.area.contains(&focused, window)
        });
        if is_elsewhere {
            cx.defer_in(window, |_, _, cx| cx.emit(NameDialogEvent::Cancelled));
        }
    }

    fn name(&self) -> Div {
        let p = palette();
        let caption = div()
            .mb(px(CAPTION_GAP))
            .text_size(px(text::SMALL))
            .line_height(px(text::LINE_SMALL))
            .text_color(p.text_dim)
            .child("Name");
        let problem = self.problem.clone().map(|problem| {
            div()
                .mt(px(space::ITEM_Y))
                .text_color(p.danger_text)
                .child(problem)
        });
        div()
            .mt(px(space::INSET_PAD))
            .child(caption)
            .child(self.field.clone())
            .children(problem)
    }
}

impl Render for NameDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.give_way(window, cx);
        let now = self.born.elapsed().as_secs_f64();
        let alpha = fade_in(&mut self.opened, true, now, window);
        let cancel = labelled(button("name-dialog-cancel", "Cancel", true), "Cancel")
            .on_click(cx.listener(|dialog, _, window, cx| dialog.cancel(window, cx)));
        let (label, fill) = (self.naming.confirm(), palette().accent);
        let confirm = labelled(
            primary_button("name-dialog-confirm", label, fill, true),
            label,
        )
        .on_click(cx.listener(|dialog, _, window, cx| dialog.submit(window, cx)));
        let panel = confirm_panel("name-dialog", self.naming.title())
            .w(px(WIDTH))
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(self.name())
            .child(actions().child(cancel).child(confirm));
        let panel = self.focus.scope_with_default(
            panel,
            cx.listener(|dialog, _, window, cx| dialog.submit(window, cx)),
            cx.listener(|dialog, _, window, cx| dialog.cancel(window, cx)),
        );
        let shade = backdrop("name-dialog-backdrop", alpha, panel)
            .on_click(cx.listener(|dialog, _, window, cx| dialog.cancel(window, cx)));
        let viewport = window.viewport_size();
        let layer = div()
            .track_focus(&self.area)
            .on_action(|_: &OpenNewThread, _, _| {})
            .on_action(|_: &ShowThreads, _, _| {})
            .on_action(|_: &EarlierThread, _, _| {})
            .on_action(|_: &NextThread, _, _| {})
            .on_action(|_: &PreviousThread, _, _| {})
            .relative()
            .w(viewport.width)
            .h(viewport.height)
            .font_family(theme::fonts(cx).body.clone())
            .text_size(px(text::BODY))
            .line_height(px(text::LINE_BODY))
            .text_color(palette().text)
            .child(shade);
        deferred(anchored().position(point(px(0.0), px(0.0))).child(layer))
    }
}
