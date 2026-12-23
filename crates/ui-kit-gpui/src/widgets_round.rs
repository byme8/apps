use gpui::{Div, ElementId, SharedString, Stateful, div, prelude::*, px};

use crate::theme::{self, palette, space};
use crate::widgets::{self, labelled, tip_above};
use crate::{glyph, snapshot};

pub const ROUND_SIZE: f32 = 32.0;
pub const PILL_PAD_X: f32 = 14.0;
const ARROW_SIZE: f32 = 16.0;
const SQUARE_SIZE: f32 = 8.0;
const SQUARE_RADIUS: f32 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Round {
    Send,
    Queue,
    Steer,
    Stop,
}

pub fn round_button(
    id: impl Into<ElementId>,
    kind: Round,
    label: impl Into<SharedString>,
    enabled: bool,
) -> Stateful<Div> {
    let p = palette();
    let label = label.into();
    let (fill, name) = match kind {
        Round::Send | Round::Queue | Round::Steer => (p.primary, "primary button"),
        Round::Stop => (p.stop, "button"),
    };
    let ink = if enabled { p.on_fill } else { p.text_dim };
    let drawn = |glyph: char| {
        div()
            .font_family(theme::icon_family())
            .text_size(px(ARROW_SIZE))
            .line_height(px(ARROW_SIZE))
            .child(SharedString::from(glyph.to_string()))
    };
    let mark = match kind {
        Round::Send => drawn(glyph::ARROW_UP),
        Round::Queue => drawn(glyph::LIST_PLUS),
        Round::Steer => drawn(glyph::ARROW_BEND_UP_RIGHT),
        Round::Stop => div()
            .size(px(SQUARE_SIZE))
            .rounded(px(SQUARE_RADIUS))
            .bg(ink),
    };
    let b = widgets::frame_with(id, enabled, ROUND_SIZE / 2.0, 0.0)
        .size(px(ROUND_SIZE))
        .px_0()
        .children(snapshot::control(name, &label, enabled))
        .child(mark);
    let b = tip_above(b, label.clone());
    let button = labelled(widgets::filled_states(b, fill, enabled), label);
    if enabled || kind == Round::Stop {
        return button;
    }
    button
        .bg(p.control_active)
        .border_color(p.control_active)
        .text_color(p.text_dim)
        .opacity(1.0)
}

pub fn pill_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    enabled: bool,
) -> Stateful<Div> {
    let label = label.into();
    let height = space::WIDE_BUTTON_HEIGHT;
    let b = widgets::frame_with(id, enabled, height / 2.0, 1.0)
        .h(px(height))
        .px(px(PILL_PAD_X))
        .children(snapshot::control("primary button", &label, enabled))
        .child(widgets::label(label));
    widgets::filled_states(b, palette().primary, enabled)
}
