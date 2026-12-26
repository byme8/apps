use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Context, DismissEvent, Div, Entity, Pixels, Subscription, WeakEntity,
    Window, canvas, div, prelude::*, px,
};
use ui_kit_gpui::glyph;
use ui_kit_gpui::menu::{ContextMenu, MenuItem};
use ui_kit_gpui::theme::space;
use ui_kit_gpui::widgets::{
    Round, button, icon_button, labelled, pill_button, round_button, tip_above,
};

use crate::thread::Thread;
use crate::thread::message::SendMode;
use crate::ui::pane::{Pane, PaneEvent};
use crate::ui::requests::Answering;

const PICK: &str = "Choose what Enter does while the agent works";

fn described(mode: SendMode) -> &'static str {
    match mode {
        SendMode::Queue => "Queue: send when the turn ends",
        SendMode::Steer => "Steer: send into the running turn",
    }
}

#[derive(Default)]
struct Opened {
    anchor: Rc<Cell<Option<Bounds<Pixels>>>>,
    menu: Option<(Entity<ContextMenu>, Subscription)>,
}

#[derive(IntoElement)]
struct ModeMenu {
    mode: SendMode,
    pane: WeakEntity<Pane>,
}

impl ModeMenu {
    fn items(&self) -> Vec<MenuItem> {
        [SendMode::Queue, SendMode::Steer]
            .into_iter()
            .map(|mode| {
                let pane = self.pane.clone();
                MenuItem::action(described(mode), true, move |_, cx| {
                    let _ = pane.update(cx, |_, cx| cx.emit(PaneEvent::SendModePicked(mode)));
                })
                .checked(mode == self.mode)
            })
            .collect()
    }

    fn open(&self, opened: &Entity<Opened>, window: &mut Window, cx: &mut App) {
        let Some(anchor) = opened.read(cx).anchor.get() else {
            return;
        };
        let items = self.items();
        let menu = cx.new(|cx| ContextMenu::anchored_to(anchor, items, window, cx));
        opened.update(cx, |opened, cx| {
            let closed = cx.subscribe(&menu, |opened, _, _: &DismissEvent, cx| {
                opened.menu = None;
                cx.notify();
            });
            opened.menu = Some((menu, closed));
            cx.notify();
        });
    }
}

impl RenderOnce for ModeMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let opened = window.use_keyed_state("send-mode", cx, |_, _| Opened::default());
        let shown = opened.read(cx);
        let anchor = shown.anchor.clone();
        let menu = shown.menu.as_ref().map(|(menu, _)| menu.clone());
        let bounds = canvas(
            move |bounds, _, _| anchor.set(Some(bounds)),
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();
        let caret = icon_button("send-mode-pick", glyph::CARET_DOWN, None, true)
            .when(menu.is_none(), |caret| tip_above(caret, PICK))
            .on_click(move |_, window, cx| self.open(&opened, window, cx));
        div()
            .relative()
            .flex_none()
            .child(bounds)
            .child(labelled(caret, PICK))
            .children(menu)
    }
}

pub struct Filled {
    pub is_blank: bool,
    pub is_refused: bool,
}

pub fn render(
    thread: &Thread,
    can_send: bool,
    filled: &Filled,
    cx: &mut Context<Pane>,
) -> AnyElement {
    let Filled {
        is_blank: blank,
        is_refused,
    } = *filled;
    if !thread.is_busy() {
        return send_now(can_send && !blank && !is_refused, cx);
    }
    let stop = stop(cx);
    if blank {
        return stop;
    }
    if can_send {
        let send = send_now(!is_refused, cx);
        return row().child(send).child(stop).into_any_element();
    }
    let (kind, label) = match thread.mode_now() {
        SendMode::Queue => (Round::Queue, "Queue"),
        SendMode::Steer => (Round::Steer, "Steer"),
    };
    let send = round_button("send", kind, label, !is_refused).when(!is_refused, |b| {
        b.on_click(cx.listener(|pane, _, _, cx| pane.send(cx)))
    });
    let menu = thread.offers_steering().then(|| ModeMenu {
        mode: thread.send_mode(),
        pane: cx.weak_entity(),
    });
    row()
        .child(send)
        .children(menu)
        .child(stop)
        .into_any_element()
}

pub fn render_answer(answering: &Answering, thread: &Thread, cx: &mut Context<Pane>) -> AnyElement {
    let Answering {
        action,
        ready,
        goes_back,
        ..
    } = *answering;
    let back = goes_back.then(|| {
        labelled(button("previous-question", "Back", true), "Back")
            .on_click(cx.listener(|pane, _, _, cx| pane.previous_question(cx)))
    });
    let next = labelled(pill_button("next-question", action, ready), action).when(ready, |b| {
        b.on_click(cx.listener(|pane, _, window, cx| pane.next_question(window, cx)))
    });
    row()
        .children(back)
        .child(next)
        .children(thread.is_busy().then(|| stop(cx)))
        .into_any_element()
}

fn row() -> Div {
    div().flex().items_center().gap(px(space::ITEM_X))
}

fn stop(cx: &mut Context<Pane>) -> AnyElement {
    round_button("stop", Round::Stop, "Stop", true)
        .on_click(cx.listener(|pane, _, _, cx| pane.stop_by_user(cx)))
        .into_any_element()
}

fn send_now(ready: bool, cx: &mut Context<Pane>) -> AnyElement {
    round_button("send", Round::Send, "Send", ready)
        .when(ready, |b| {
            b.on_click(cx.listener(|pane, _, _, cx| pane.send(cx)))
        })
        .into_any_element()
}
