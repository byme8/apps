use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Bounds, Context, DismissEvent, Div, Entity, Focusable, Pixels, Subscription, Window,
    canvas, div, prelude::*, px,
};
use ui_kit_gpui::glyph;
use ui_kit_gpui::menu::{ContextMenu, MenuItem};
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::{icon_button, labelled, tip};

use super::Console;
use super::parts::{Field, Look, Why, press, small, text_of};
use crate::server::event::{FailureKind, SessionFailure, StopReason};
use crate::server::manual::Act;

const MAX_LINES: usize = 6;
const OTHER_ENDINGS: &str = "Other ways to end";

pub struct Reply {
    field: Field,
    anchor: Rc<Cell<Option<Bounds<Pixels>>>>,
    menu: Option<(Entity<ContextMenu>, Subscription)>,
    _submits: Subscription,
}

impl Reply {
    pub fn new(cx: &mut Context<Console>) -> Self {
        let field = cx.new(|cx| {
            TextField::new(cx)
                .multiline(1, MAX_LINES)
                .submit_on_enter()
                .disabled(true)
                .with_label("Reply as the agent")
                .with_placeholder("Reply as the agent")
        });
        let submits = cx.subscribe(&field, |console, _, event, cx| match event {
            TextFieldEvent::Submit => console.say(cx),
            TextFieldEvent::Changed | TextFieldEvent::Cancel => {}
        });
        Self {
            field,
            anchor: Rc::default(),
            menu: None,
            _submits: submits,
        }
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        window.focus(&self.field.focus_handle(cx), cx);
    }

    pub fn enable(&self, enabled: bool, cx: &mut App) {
        self.field
            .update(cx, |field, cx| field.set_disabled(!enabled, cx));
    }

    pub fn menu(&self) -> Option<Entity<ContextMenu>> {
        self.menu.as_ref().map(|(menu, _)| menu.clone())
    }

    pub fn close_menu(&mut self) {
        self.menu = None;
    }
}

fn end(reason: StopReason) -> Act {
    Act::End { reason }
}

fn fail(kind: FailureKind, message: &str, detail: &str, session_ended: bool) -> Act {
    Act::Fail {
        failure: SessionFailure {
            kind,
            message: message.to_string(),
            detail: detail.to_string(),
            session_ended,
        },
    }
}

impl Console {
    fn say(&mut self, cx: &mut Context<Self>) {
        let text = text_of(&self.reply.field, cx);
        if self.why_not_act().is_some() || text.trim().is_empty() {
            return;
        }
        self.reply
            .field
            .update(cx, |field, cx| field.set_text("", cx));
        self.act(Act::Say { text }, cx);
        cx.notify();
    }

    fn ending(
        (label, about): (&'static str, &'static str),
        why: Why,
        act: Act,
        cx: &Context<Self>,
    ) -> MenuItem {
        let console = cx.entity().downgrade();
        MenuItem::action(label, why.is_none(), move |_, cx| {
            let _ = console.update(cx, |console, cx| {
                console.act(act.clone(), cx);
                cx.notify();
            });
        })
        .tooltip(why.unwrap_or(about))
    }

    fn endings(&self, cx: &Context<Self>) -> Vec<MenuItem> {
        let (turn, session) = (self.why_not_end(), self.why_not_act());
        let signed_out = fail(
            FailureKind::SignIn,
            "The login has expired. The fake agent only pretends this; Retry is enough.",
            "",
            false,
        );
        let overloaded = fail(
            FailureKind::Agent,
            "API Error: 529 The service is overloaded. Try again in a few minutes.",
            "",
            false,
        );
        let crashed = fail(
            FailureKind::Agent,
            "The process has ended with the code 134.",
            "fatal: the heap is out of memory\n    at read (agent/files.js:118:21)",
            true,
        );
        let item = |label, about, why, act| Self::ending((label, about), why, act, cx);
        let too_long = "The reply was cut off because it became too long";
        let too_many = "The agent used up the steps it may take for one message";
        let signed = "The agent is signed out; the message returns to the message box";
        let error = "The model cannot be reached; the session goes on after Retry";
        let crash = "The agent's process ends, and the session with it";
        let exit = "The server that Harness talks to ends";
        vec![
            item("Token limit", too_long, turn, end(StopReason::MaxTokens)),
            item(
                "Too many turns",
                too_many,
                turn,
                end(StopReason::MaxTurnRequests),
            ),
            item(
                "Refusal",
                "The model refuses to go on",
                turn,
                end(StopReason::Refusal),
            ),
            MenuItem::separator(),
            item("Sign-in error", signed, turn, signed_out),
            item("Agent error", error, turn, overloaded),
            MenuItem::separator(),
            item("Crash", crash, session, crashed),
            item("Server exit", exit, session, Act::Exit {}),
        ]
    }

    fn open_endings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(anchor) = self.reply.anchor.get() else {
            return;
        };
        let items = self.endings(cx);
        let menu = cx.new(|cx| ContextMenu::anchored_to(anchor, items, window, cx));
        let closed = cx.subscribe(&menu, |console, _, _: &DismissEvent, cx| {
            console.reply.menu = None;
            cx.notify();
        });
        self.reply.menu = Some((menu, closed));
        cx.notify();
    }

    fn end_controls(&self, cx: &Context<Self>) -> Div {
        let why = self.why_not_act();
        let turn = press(
            Look::Plain,
            "end-turn",
            "End turn",
            self.why_not_end(),
            cx,
            |console, _, cx| {
                console.act(end(StopReason::EndTurn), cx);
                cx.notify();
            },
        );
        let anchor = self.reply.anchor.clone();
        let bounds = canvas(
            move |bounds, _, _| anchor.set(Some(bounds)),
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();
        let more = icon_button("other-endings", glyph::CARET_DOWN, None, why.is_none());
        let more = labelled(more, OTHER_ENDINGS)
            .relative()
            .child(bounds)
            .when(self.reply.menu.is_none(), |b| {
                b.hoverable_tooltip(tip(why.unwrap_or(OTHER_ENDINGS)))
            })
            .when(why.is_none(), |b| {
                b.on_click(cx.listener(|console, _, window, cx| console.open_endings(window, cx)))
            });
        div().flex().flex_none().child(turn).child(more)
    }

    pub fn reply_area(&self, cx: &Context<Self>) -> Div {
        let p = palette();
        let hint = match self.why_not_act() {
            Some(why) => format!("{why}."),
            None if self.desk().state.in_turn => {
                "Enter streams the reply, Shift+Enter starts a new line".to_string()
            }
            None => "No message is waiting: what you do shows up as background work".to_string(),
        };
        div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(space::ITEM_Y))
            .px(px(space::CARD_PAD))
            .py(px(space::INSET_PAD))
            .bg(p.sidebar)
            .border_t_1()
            .border_color(p.line)
            .child(
                div()
                    .flex()
                    .items_end()
                    .gap(px(space::ITEM_X))
                    .child(div().flex_1().min_w_0().child(self.reply.field.clone()))
                    .child(self.end_controls(cx)),
            )
            .child(small(hint))
    }
}
