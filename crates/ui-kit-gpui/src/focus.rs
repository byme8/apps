use std::rc::Rc;

use gpui::{
    App, BorderStyle, Canvas, Corners, Div, Edges, ElementId, FocusHandle, Hsla, KeyBinding,
    KeyContext, MouseButton, NoAction, Role, SharedString, Stateful, Window, actions, canvas, div,
    prelude::*, px, quad,
};

use crate::theme::palette;

actions!(
    ui_kit_focus,
    [
        FocusNext,
        FocusPrev,
        GroupNext,
        GroupPrev,
        FocusHome,
        SelectRadio
    ]
);

pub const RING_OFFSET: f32 = 2.0;
pub const RING_WIDTH: f32 = 2.0;
pub const TAB_ORDER_CONTEXT: &str = "KitTabOrder";
pub(crate) const CONTROL: &str = "KitControl";
const PRESS: &str = "KitPress";
const TOGGLE: &str = "KitToggle";
const RADIO: &str = "KitRadio";
const RAIL: &str = "KitRail";
const RADIO_GROUP: &str = "KitRadioGroup";
const APP_OWNED: &str = "KitAppOwned";
pub(crate) const STEP_LIMIT: usize = 512;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Button,
    Checkbox,
    Radio,
    RailItem,
}

impl Kind {
    fn context(self) -> &'static str {
        match self {
            Kind::Button => "KitControl KitPress",
            Kind::Checkbox => "KitControl KitToggle",
            Kind::Radio => "KitControl KitToggle KitRadio",
            Kind::RailItem => "KitControl KitPress KitRail",
        }
    }
}

pub fn bind_keys(cx: &mut App) {
    let mut bindings = Vec::new();
    for ctx in [
        CONTROL,
        TAB_ORDER_CONTEXT,
        crate::dialog_focus::DIALOG_CONTEXT,
    ] {
        bindings.push(KeyBinding::new("tab", FocusNext, Some(ctx)));
        bindings.push(KeyBinding::new("shift-tab", FocusPrev, Some(ctx)));
    }
    bindings.extend([
        KeyBinding::new("space", NoAction, Some(PRESS)),
        KeyBinding::new("enter", NoAction, Some(PRESS)),
        KeyBinding::new("space", NoAction, Some(TOGGLE)),
        KeyBinding::new("down", GroupNext, Some(RADIO)),
        KeyBinding::new("right", GroupNext, Some(RADIO)),
        KeyBinding::new("up", GroupPrev, Some(RADIO)),
        KeyBinding::new("left", GroupPrev, Some(RADIO)),
        KeyBinding::new("down", GroupNext, Some(RAIL)),
        KeyBinding::new("up", GroupPrev, Some(RAIL)),
        KeyBinding::new(
            "enter",
            crate::number_field::StartEdit,
            Some("KitNumberField"),
        ),
    ]);
    cx.bind_keys(bindings);
}

pub fn ring(radius: f32, border: f32) -> Div {
    let out = -(border + RING_OFFSET + RING_WIDTH);
    div()
        .absolute()
        .top(px(out))
        .left(px(out))
        .right(px(out))
        .bottom(px(out))
        .rounded(px(radius + RING_OFFSET + RING_WIDTH))
        .border(px(RING_WIDTH))
        .border_color(palette().primary)
}

// WORKAROUND: gpui exposes a div's focus-visible state only through that div's own style, and only the text style cascades to the hitbox-free ring child; the marker cascades, so a control must not nest another control.
const RING_SIGNAL: Hsla = Hsla {
    h: 0.123456,
    s: 1.0,
    l: 0.5,
    a: 0.0,
};

fn control_ring(radius: f32, border: f32) -> Canvas<()> {
    let out = -(border + RING_OFFSET + RING_WIDTH);
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            if window.text_style().background_color == Some(RING_SIGNAL) {
                window.paint_quad(quad(
                    bounds,
                    Corners::all(px(radius + RING_OFFSET + RING_WIDTH)),
                    gpui::transparent_black(),
                    Edges::all(px(RING_WIDTH)),
                    palette().primary,
                    BorderStyle::Solid,
                ));
            }
        },
    )
    .absolute()
    .top(px(out))
    .left(px(out))
    .right(px(out))
    .bottom(px(out))
}

pub(crate) fn control(
    el: Stateful<Div>,
    kind: Kind,
    enabled: bool,
    radius: f32,
    border: f32,
) -> Stateful<Div> {
    let el = el
        .tab_index(0)
        .tab_stop(enabled)
        .key_context(kind.context())
        .relative()
        .min_w_0()
        .focus_visible(|s| s.text_bg(RING_SIGNAL))
        .child(control_ring(radius, border))
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            if enabled {
                let before = window.focused(cx);
                window.defer(cx, move |window, cx| settle_click(before, window, cx));
            } else {
                window.prevent_default();
            }
        })
        .on_action(|_: &FocusNext, window, cx| window.focus_next(cx))
        .on_action(|_: &FocusPrev, window, cx| window.focus_prev(cx));
    let el = match kind {
        Kind::Radio => el
            .on_action(|_: &GroupNext, window, cx| select_in_group(true, window, cx))
            .on_action(|_: &GroupPrev, window, cx| select_in_group(false, window, cx)),
        Kind::RailItem => el
            .on_action(|_: &GroupNext, window, cx| {
                step_in_group(true, window, cx);
            })
            .on_action(|_: &GroupPrev, window, cx| {
                step_in_group(false, window, cx);
            }),
        _ => el,
    };
    if matches!(kind, Kind::Checkbox | Kind::Radio) {
        el.capture_key_down(|e, window, _| {
            if e.keystroke.key == "enter" {
                window.prevent_default();
            }
        })
    } else {
        el
    }
}

pub(crate) fn settle_click(before: Option<FocusHandle>, window: &mut Window, cx: &mut App) {
    let Some(clicked) = window.focused(cx) else {
        return;
    };
    if before.as_ref() == Some(&clicked)
        || !window
            .context_stack()
            .last()
            .is_some_and(|c| c.contains(CONTROL))
    {
        return;
    }
    if let Some(scope) = before.as_ref().filter(|b| b.contains(&clicked, window)) {
        window.focus(scope, cx);
        return;
    }
    clicked.dispatch_action(&FocusHome, window, cx);
    if window.focused(cx).as_ref() == Some(&clicked) {
        match before {
            Some(before) => window.focus(&before, cx),
            None => window.blur(cx),
        }
    }
}

pub fn focus_home<E: InteractiveElement>(el: E, handle: &FocusHandle) -> E {
    let home = handle.clone();
    el.on_action(move |_: &FocusHome, window, cx| window.focus(&home, cx))
}

pub fn radio_group(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Stateful<Div> {
    let id = id.into();
    let mut context = KeyContext::default();
    context.add(RADIO_GROUP);
    context.set("group", id.clone());
    div()
        .id(ElementId::Name(id))
        .role(Role::RadioGroup)
        .aria_label(label)
        .key_context(context)
}

pub fn on_select(
    radio: Stateful<Div>,
    handler: impl Fn(&SelectRadio, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let handler = Rc::new(handler);
    let clicked = handler.clone();
    radio
        .on_click(move |_, window, cx| clicked(&SelectRadio, window, cx))
        .on_action(move |action: &SelectRadio, window, cx| handler(action, window, cx))
}

pub fn app_owned(el: Stateful<Div>, handle: &FocusHandle) -> Stateful<Div> {
    let target = handle.clone();
    el.key_context(APP_OWNED)
        .track_focus(handle)
        .focus_visible(|s| s)
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            window.focus(&target, cx)
        })
}

pub fn tab_order<E: InteractiveElement>(el: E) -> E {
    el.on_action(|_: &FocusNext, window, cx| window.focus_next(cx))
        .on_action(|_: &FocusPrev, window, cx| window.focus_prev(cx))
}

pub(crate) fn step(forward: bool, window: &mut Window, cx: &mut App) {
    if forward {
        window.focus_next(cx);
    } else {
        window.focus_prev(cx);
    }
}

fn select_in_group(forward: bool, window: &mut Window, cx: &mut App) {
    if step_in_group(forward, window, cx) {
        window.dispatch_action(Box::new(SelectRadio), cx);
    }
}

fn step_in_group(forward: bool, window: &mut Window, cx: &mut App) -> bool {
    let start = window.focused(cx);
    let group = window.context_stack();
    for _ in 0..STEP_LIMIT {
        step(forward, window, cx);
        let now = window.focused(cx);
        if now == start {
            return false;
        }
        if window.context_stack() == group {
            return true;
        }
    }
    if let Some(start) = start {
        window.focus(&start, cx);
    }
    false
}
