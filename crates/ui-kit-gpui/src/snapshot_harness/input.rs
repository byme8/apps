use gpui::{
    AnyWindowHandle, Bounds, HeadlessAppContext, Keystroke, Modifiers, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, PlatformInput, Point, ScrollDelta, ScrollEvent, point,
    px,
};

use crate::{inspect, snapshot};

const MAX_SCROLLS: usize = 200;
const SCROLL_STEP: f32 = 40.0;
const DRAG_START: f32 = 8.0;
const ONTO: &str = " -> ";

pub fn draw(cx: &mut HeadlessAppContext, window: AnyWindowHandle) -> String {
    cx.update_window(window, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        snapshot::layout_text(window.viewport_size(), inspect::entries(cx))
    })
    .expect("draw the headless window")
}

pub fn send(cx: &mut HeadlessAppContext, window: AnyWindowHandle, input: PlatformInput) {
    cx.update_window(window, |_, window, cx| {
        window.dispatch_event(input, cx);
    })
    .expect("send input to the headless window");
    cx.run_until_parked();
}

fn move_to(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
    position: Point<Pixels>,
    pressed_button: Option<MouseButton>,
) {
    let moved = MouseMoveEvent {
        position,
        pressed_button,
        modifiers: Modifiers::default(),
    };
    send(cx, window, PlatformInput::MouseMove(moved));
    draw(cx, window);
}

pub fn point_at(cx: &mut HeadlessAppContext, window: AnyWindowHandle, position: Point<Pixels>) {
    move_to(cx, window, position, None);
}

fn hold(cx: &mut HeadlessAppContext, window: AnyWindowHandle, position: Point<Pixels>) {
    point_at(cx, window, position);
    let down = MouseDownEvent {
        button: MouseButton::Left,
        position,
        modifiers: Modifiers::default(),
        click_count: 1,
        first_mouse: false,
    };
    send(cx, window, PlatformInput::MouseDown(down));
    draw(cx, window);
}

fn release(cx: &mut HeadlessAppContext, window: AnyWindowHandle, position: Point<Pixels>) {
    let up = MouseUpEvent {
        button: MouseButton::Left,
        position,
        modifiers: Modifiers::default(),
        click_count: 1,
    };
    send(cx, window, PlatformInput::MouseUp(up));
}

pub fn click(cx: &mut HeadlessAppContext, window: AnyWindowHandle, position: Point<Pixels>) {
    hold(cx, window, position);
    release(cx, window, position);
}

pub fn scroll(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
    position: Point<Pixels>,
    by: f32,
) {
    let scrolled = ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.0), px(by))),
        ..ScrollEvent::default()
    };
    send(cx, window, PlatformInput::Scroll(scrolled));
}

fn placed(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
    control: &str,
) -> Option<(Bounds<Pixels>, Bounds<Pixels>)> {
    let (name, nth) = control
        .rsplit_once(" #")
        .and_then(|(name, nth)| Some((name, nth.parse::<usize>().ok()?)))
        .unwrap_or((control, 1));
    draw(cx, window);
    cx.update(|cx| {
        inspect::entries(cx)
            .iter()
            .filter(|entry| entry.name.as_ref() == name)
            .nth(nth.saturating_sub(1))
            .map(|entry| (entry.bounds, entry.clip))
    })
}

fn middle(cx: &mut HeadlessAppContext, window: AnyWindowHandle) -> Point<Pixels> {
    cx.update_window(window, |_, window, _| {
        let size = window.viewport_size();
        point(size.width / 2.0, size.height / 2.0)
    })
    .expect("measure the headless window")
}

pub fn reveal(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
    control: &str,
) -> Point<Pixels> {
    for _ in 0..MAX_SCROLLS {
        let Some((bounds, clip)) = placed(cx, window, control) else {
            let shown = draw(cx, window);
            panic!("there is no {control} in\n{shown}");
        };
        let center = bounds.center();
        if clip.contains(&center) {
            return center;
        }
        let over = if clip.is_empty() {
            middle(cx, window)
        } else {
            clip.center()
        };
        let is_above = center.y < over.y;
        let by = if is_above { SCROLL_STEP } else { -SCROLL_STEP };
        scroll(cx, window, over, by);
    }
    panic!("{control} cannot be scrolled into view");
}

pub fn press(cx: &mut HeadlessAppContext, window: AnyWindowHandle, control: &str) {
    let at = reveal(cx, window, control);
    click(cx, window, at);
}

fn in_view(cx: &mut HeadlessAppContext, window: AnyWindowHandle, control: &str) -> Point<Pixels> {
    let at = placed(cx, window, control)
        .map(|(bounds, clip)| (bounds.center(), clip))
        .filter(|(center, clip)| clip.contains(center));
    match at {
        Some((center, _)) => center,
        None => {
            let shown = draw(cx, window);
            panic!("{control} is not in view in\n{shown}")
        }
    }
}

pub fn drag(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
    control: &str,
    onto: &str,
) -> Point<Pixels> {
    let from = in_view(cx, window, control);
    let to = in_view(cx, window, onto);
    let started = from + point(px(DRAG_START), px(0.0));
    hold(cx, window, from);
    for position in [started, to] {
        move_to(cx, window, position, Some(MouseButton::Left));
    }
    to
}

pub fn drag_and_drop(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
    control: &str,
    onto: &str,
) {
    let to = drag(cx, window, control, onto);
    release(cx, window, to);
}

fn ends(controls: &str) -> (&str, &str) {
    controls
        .split_once(ONTO)
        .unwrap_or_else(|| panic!("the step {controls} does not name two controls"))
}

pub fn key(cx: &mut HeadlessAppContext, window: AnyWindowHandle, keystroke: Keystroke) {
    draw(cx, window);
    cx.update_window(window, |_, window, cx| {
        window.dispatch_keystroke(keystroke, cx);
    })
    .expect("send a key to the headless window");
    cx.run_until_parked();
}

pub fn type_text(cx: &mut HeadlessAppContext, window: AnyWindowHandle, text: &str) {
    for character in text.chars() {
        let typed = Keystroke {
            modifiers: Modifiers::default(),
            key: character.to_lowercase().to_string(),
            key_char: Some(character.to_string()),
        };
        key(cx, window, typed);
    }
}

pub fn perform(cx: &mut HeadlessAppContext, window: AnyWindowHandle, step: &str) {
    match step.split_once(' ') {
        Some(("press", control)) => press(cx, window, control),
        Some(("hover", control)) => {
            let at = reveal(cx, window, control);
            point_at(cx, window, at);
        }
        Some(("drag", controls)) => {
            let (control, onto) = ends(controls);
            drag(cx, window, control, onto);
        }
        Some(("drop", controls)) => {
            let (control, onto) = ends(controls);
            drag_and_drop(cx, window, control, onto);
        }
        Some(("type", text)) => type_text(cx, window, text),
        Some(("key", name)) => {
            let os = cx.update(|cx| cx.platform_info().os);
            let keystroke = Keystroke::parse_with_os(name, os).expect("read the key of a step");
            key(cx, window, keystroke);
        }
        _ => panic!("the step {step} is not known"),
    }
}
