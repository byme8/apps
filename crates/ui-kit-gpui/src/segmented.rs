use std::rc::Rc;

use gpui::{
    App, Div, ElementId, Role, SharedString, Stateful, Toggled, Window, div, prelude::*, px,
};

use crate::elevation;
use crate::focus::{self, Kind};
use crate::snapshot;
use crate::theme::{self, ModeKind, palette, text};
use crate::widgets::tip;

pub const SEGMENTED_HEIGHT: f32 = 28.0;
pub const SEGMENTED_PAD: f32 = 2.0;
pub const SEGMENTED_RADIUS: f32 = 8.0;
pub const SEGMENT_RADIUS: f32 = 6.0;
pub const SEGMENT_PAD_X: f32 = 11.0;
const TRACK_ALPHA: f32 = 0.044;
const ACTIVE_ALPHA: f32 = 0.079;
pub const SEGMENT_GLYPH_GAP: f32 = 4.0;
const LONGEST_SHRINK: f32 = 1_000_000.0;

type OnSelect = Rc<dyn Fn(usize, &mut Window, &mut App)>;

pub struct Segment {
    pub label: SharedString,
    pub glyph: Option<char>,
    pub tooltip: Option<SharedString>,
    pub enabled: bool,
}

impl Segment {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            glyph: None,
            tooltip: None,
            enabled: true,
        }
    }

    pub fn glyph(mut self, glyph: char) -> Self {
        self.glyph = Some(glyph);
        self
    }

    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

pub fn segmented(
    id: impl Into<ElementId>,
    items: impl IntoIterator<Item = Segment>,
    active: usize,
    on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let on_select = Rc::new(on_select);
    let items: Vec<Segment> = items.into_iter().collect();
    let length = |item: &Segment| item.label.chars().count();
    let longest = items.iter().map(length).max();
    let segments =
        items.into_iter().enumerate().map(|(i, item)| {
            let gives_way = Some(length(&item)) == longest;
            segment(("segment", i), item, i == active, on_select.clone(), i)
                .flex_shrink(if gives_way { LONGEST_SHRINK } else { 1.0 })
        });
    track().id(id.into()).role(Role::TabList).children(segments)
}

pub fn toggle_button(
    id: impl Into<ElementId>,
    item: Segment,
    on: bool,
    on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> Div {
    let enabled = item.enabled;
    let state = match (on, enabled) {
        (true, true) => " on",
        (true, false) => " on disabled",
        (false, true) => "",
        (false, false) => " disabled",
    };
    let mark = snapshot::tag(format!("toggle \"{}\"{state}", item.label));
    let button = face(id, item, on)
        .role(Role::Button)
        .aria_toggled(if on { Toggled::True } else { Toggled::False })
        .children(mark)
        .when(enabled, |button| {
            button.on_click(move |_, window, cx| on_toggle(!on, window, cx))
        });
    track().child(button)
}

fn track() -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .h(px(SEGMENTED_HEIGHT))
        .p(px(SEGMENTED_PAD))
        .gap(px(SEGMENTED_PAD))
        .rounded(px(SEGMENTED_RADIUS))
        .bg(match theme::mode() {
            ModeKind::Dark => theme::tint(palette().text_strong, TRACK_ALPHA),
            ModeKind::Light => palette().raised,
        })
}

fn segment(
    id: impl Into<ElementId>,
    item: Segment,
    active: bool,
    on_select: OnSelect,
    index: usize,
) -> Stateful<Div> {
    let enabled = item.enabled;
    let label = item.label.clone();
    let mark = snapshot::control("segment", &label, enabled);
    face(id, item, active)
        .role(Role::Tab)
        .aria_selected(active)
        .children(mark)
        .when(enabled, |segment| {
            segment.on_click(move |_, window, cx| on_select(index, window, cx))
        })
}

fn face(id: impl Into<ElementId>, item: Segment, active: bool) -> Stateful<Div> {
    let p = palette();
    let enabled = item.enabled;
    let glyph = item.glyph.map(|glyph| {
        div()
            .flex_none()
            .font_family(theme::icon_family())
            .text_size(px(text::SMALL))
            .line_height(px(text::SMALL))
            .child(SharedString::from(glyph.to_string()))
    });
    let base = div()
        .id(id)
        .flex()
        .min_w_0()
        .items_center()
        .h_full()
        .px(px(SEGMENT_PAD_X))
        .rounded(px(SEGMENT_RADIUS))
        .text_size(px(text::CONTROL))
        .font_weight(theme::MEDIUM)
        .whitespace_nowrap()
        .aria_label(item.label.clone())
        .when(glyph.is_some(), |base| base.gap(px(SEGMENT_GLYPH_GAP)))
        .children(glyph)
        .child(div().min_w_0().truncate().child(item.label));
    let base = focus::control(base, Kind::Button, enabled, SEGMENT_RADIUS, 0.0)
        .when_some(item.tooltip, |b, t| b.hoverable_tooltip(tip(t)));
    let base = if active {
        base.bg(match theme::mode() {
            ModeKind::Dark => theme::tint(p.text_strong, ACTIVE_ALPHA),
            ModeKind::Light => p.canvas,
        })
        .text_color(p.text)
        .shadow(elevation::control())
    } else {
        base.text_color(p.text_dim)
    };
    if !enabled {
        return base.opacity(theme::DISABLED_ALPHA);
    }
    base.cursor_pointer()
        .when(!active, |b| b.hover(move |s| s.text_color(p.text)))
}
