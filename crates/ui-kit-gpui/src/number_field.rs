use std::ops::RangeInclusive;

use gpui::{
    App, Context, DispatchPhase, Entity, EventEmitter, FocusHandle, Focusable, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Role, SharedString, Subscription, Window, actions, canvas, div, prelude::*, px,
};

use crate::focus::{self, FocusNext, FocusPrev};
use crate::text_field::{TextField, TextFieldEvent};
use crate::theme::{self, palette, radius, space, text};

pub const DRAG_THRESHOLD: f32 = 3.0;
pub const KEY_CONTEXT: &str = "KitControl KitNumberField";

actions!(ui_kit_number_field, [StartEdit]);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NumberFieldEvent {
    Changed(f64),
    EditStarted,
    EditEnded,
}

#[derive(Clone, Copy)]
struct Drag {
    start_x: Pixels,
    start_value: f64,
    scrubbing: bool,
}

pub struct NumberField {
    value: f64,
    range: RangeInclusive<f64>,
    speed: f64,
    format: fn(f64) -> String,
    parse: fn(&str) -> Option<f64>,
    label: SharedString,
    editor: Entity<TextField>,
    focus: FocusHandle,
    editing: bool,
    return_focus: Option<FocusHandle>,
    drag: Option<Drag>,
    disabled: bool,
    _subscriptions: [Subscription; 2],
}

impl EventEmitter<NumberFieldEvent> for NumberField {}

impl NumberField {
    pub fn new(
        value: f64,
        range: RangeInclusive<f64>,
        speed: f64,
        format: fn(f64) -> String,
        parse: fn(&str) -> Option<f64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let editor = cx.new(TextField::new);
        let events = cx.subscribe_in(&editor, window, |this, _, event, window, cx| match event {
            TextFieldEvent::Submit => this.commit(window, cx),
            TextFieldEvent::Cancel => this.finish_edit(window, cx),
            TextFieldEvent::Changed => {}
        });
        let focus = editor.focus_handle(cx);
        let blur = cx.on_blur(&focus, window, |this, window, cx| this.commit(window, cx));
        Self {
            value: value.clamp(*range.start(), *range.end()),
            range,
            speed,
            format,
            parse,
            label: SharedString::default(),
            editor,
            focus: cx.focus_handle().tab_stop(true),
            editing: false,
            return_focus: None,
            drag: None,
            disabled: false,
            _subscriptions: [events, blur],
        }
    }

    pub fn with_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn disabled(mut self, disabled: bool, cx: &mut App) -> Self {
        self.apply_disabled(disabled, cx);
        self
    }

    pub fn set_disabled(&mut self, disabled: bool, window: &mut Window, cx: &mut Context<Self>) {
        if disabled == self.disabled {
            return;
        }
        if disabled {
            self.finish_edit(window, cx);
            if self.drag.take().is_some_and(|d| d.scrubbing) {
                cx.emit(NumberFieldEvent::EditEnded);
            }
        }
        self.apply_disabled(disabled, cx);
        cx.notify();
    }

    fn apply_disabled(&mut self, disabled: bool, cx: &mut App) {
        self.focus = self.focus.clone().tab_stop(!disabled);
        self.disabled = disabled;
        self.editor.update(cx, |field, cx| field.set_disabled(disabled, cx));
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    pub fn value(&self) -> f64 {
        self.value
    }

    pub fn set_value(&mut self, value: f64, cx: &mut Context<Self>) {
        let value = self.clamp(value);
        if value != self.value {
            self.value = value;
            cx.notify();
        }
    }

    pub fn set_range(&mut self, range: RangeInclusive<f64>, cx: &mut Context<Self>) {
        self.range = range;
        self.value = self.clamp(self.value);
        cx.notify();
    }

    pub fn is_editing(&self) -> bool {
        self.editing
    }

    fn clamp(&self, value: f64) -> f64 {
        value.clamp(*self.range.start(), *self.range.end())
    }

    fn start_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.editing = true;
        self.return_focus = window.focused(cx);
        let text = (self.format)(self.value);
        self.editor.update(cx, |field, cx| {
            field.set_text(text, cx);
            field.select_all(cx);
            field.focus(window, cx);
        });
        cx.emit(NumberFieldEvent::EditStarted);
        cx.notify();
    }

    fn commit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editing {
            return;
        }
        if let Some(value) = (self.parse)(self.editor.read(cx).text()).map(|v| self.clamp(v))
            && value != self.value
        {
            self.value = value;
            cx.emit(NumberFieldEvent::Changed(value));
        }
        self.finish_edit(window, cx);
    }

    fn finish_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.editing {
            return;
        }
        self.editing = false;
        let back = self.return_focus.take();
        if self.editor.read(cx).is_focused(window) {
            match back.filter(|h| *h == self.focus || h.is_rendered(window)) {
                Some(handle) => window.focus(&handle, cx),
                None => window.blur(cx),
            }
        }
        cx.emit(NumberFieldEvent::EditEnded);
        cx.notify();
    }

    fn key_down(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let k = &e.keystroke;
        if k.modifiers.modified() {
            return;
        }
        let typed = k
            .key_char
            .as_deref()
            .filter(|c| c.len() == 1 && c.chars().all(|c| c.is_ascii_digit() || c == '-' || c == '.'));
        let Some(typed) = typed.map(str::to_owned) else {
            return;
        };
        cx.stop_propagation();
        self.start_edit(window, cx);
        self.editor.update(cx, |field, cx| field.set_text(typed, cx));
    }

    fn on_start_edit(&mut self, _: &StartEdit, window: &mut Window, cx: &mut Context<Self>) {
        self.start_edit(window, cx);
    }

    fn press(&mut self, e: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let before = window.focused(cx);
        window.defer(cx, move |window, cx| focus::settle_click(before, window, cx));
        self.drag = Some(Drag {
            start_x: e.position.x,
            start_value: self.value,
            scrubbing: false,
        });
        cx.notify();
    }

    fn scrub(&mut self, e: &MouseMoveEvent, cx: &mut Context<Self>) {
        let Some(drag) = self.drag.as_mut() else {
            return;
        };
        if e.pressed_button != Some(MouseButton::Left) {
            return;
        }
        let dx = f32::from(e.position.x - drag.start_x);
        if !drag.scrubbing {
            if dx.abs() < DRAG_THRESHOLD {
                return;
            }
            drag.scrubbing = true;
            cx.emit(NumberFieldEvent::EditStarted);
        }
        let start = drag.start_value;
        let value = self.clamp(start + f64::from(dx) * self.speed);
        if value != self.value {
            self.value = value;
            cx.emit(NumberFieldEvent::Changed(value));
        }
        cx.notify();
    }

    fn release(&mut self, _: &MouseUpEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        if drag.scrubbing {
            cx.emit(NumberFieldEvent::EditEnded);
            cx.notify();
        } else {
            self.start_edit(window, cx);
        }
    }
}

impl Render for NumberField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        if self.editing {
            let outside = canvas(
                |_, _, _| (),
                move |bounds, (), window, _| {
                    window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
                        if phase == DispatchPhase::Capture && !bounds.contains(&e.position) {
                            this.update(cx, |f, cx| f.commit(window, cx));
                        }
                    });
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full();
            return div()
                .relative()
                .w_full()
                .child(self.editor.clone())
                .child(outside)
                .into_any_element();
        }
        let p = palette();
        let dragging = self.drag.is_some();
        let tracker = canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                if !dragging {
                    return;
                }
                let moved = this.clone();
                window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble {
                        moved.update(cx, |f, cx| f.scrub(e, cx));
                    }
                });
                let released = this.clone();
                window.on_mouse_event(move |e: &MouseUpEvent, phase, window, cx: &mut App| {
                    if phase == DispatchPhase::Bubble && e.button == MouseButton::Left {
                        released.update(cx, |f, cx| f.release(e, window, cx));
                    }
                });
            },
        )
        .absolute()
        .size_0();
        let enabled = !self.disabled;
        let ring = (enabled && self.focus.is_focused(window) && window.last_input_was_keyboard())
            .then(|| focus::ring(radius::BUTTON, 0.0));
        let field = div()
            .id(("number-field", cx.entity_id()))
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus)
            .on_action(|_: &FocusNext, window, cx| window.focus_next(cx))
            .on_action(|_: &FocusPrev, window, cx| window.focus_prev(cx))
            .role(Role::SpinButton)
            .aria_label(self.label.clone())
            .aria_numeric_value(self.value)
            .aria_min_numeric_value(*self.range.start())
            .aria_max_numeric_value(*self.range.end())
            .relative()
            .flex()
            .items_center()
            .w_full()
            .h(px(space::CONTROL_HEIGHT))
            .px(px(space::ITEM_X))
            .rounded(px(radius::BUTTON))
            .border_1()
            .border_color(if dragging { p.text_dim } else { p.line })
            .bg(if dragging { p.select } else { p.raised })
            .text_size(px(text::BODY))
            .text_color(if dragging { p.text_strong } else { p.text })
            .whitespace_nowrap()
            .overflow_hidden()
            .child(tracker)
            .child((self.format)(self.value));
        let field = if enabled {
            field
                .on_key_down(cx.listener(Self::key_down))
                .on_action(cx.listener(Self::on_start_edit))
                .cursor_ew_resize()
                .hover(move |s| {
                    s.bg(p.raised_hover)
                        .border_color(p.text_dim)
                        .text_color(p.text_strong)
                })
                .active(move |s| s.bg(p.select))
                .on_mouse_down(MouseButton::Left, cx.listener(Self::press))
        } else {
            field
                .opacity(theme::DISABLED_ALPHA)
                .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
        };
        div()
            .relative()
            .w_full()
            .child(field)
            .children(ring)
            .into_any_element()
    }
}
