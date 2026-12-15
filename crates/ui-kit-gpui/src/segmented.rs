use std::rc::Rc;

use gpui::{App, Div, ElementId, Role, SharedString, Stateful, Window, div, prelude::*, px};

use crate::focus::{self, Kind};
use crate::snapshot;
use crate::theme::{self, palette, text};
use crate::widgets::tip;

pub const SEGMENTED_HEIGHT: f32 = 24.0;
pub const SEGMENTED_PAD: f32 = 2.0;
pub const SEGMENTED_RADIUS: f32 = 6.0;
pub const SEGMENT_RADIUS: f32 = 4.0;
pub const SEGMENT_PAD_X: f32 = 8.0;

type OnSelect = Rc<dyn Fn(usize, &mut Window, &mut App)>;

pub struct Segment {
    pub label: SharedString,
    pub tooltip: Option<SharedString>,
    pub enabled: bool,
}

impl Segment {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            tooltip: None,
            enabled: true,
        }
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
    let p = palette();
    let on_select = Rc::new(on_select);
    let id = id.into();
    let segments = items
        .into_iter()
        .enumerate()
        .map(|(i, item)| segment(("segment", i), item, i == active, on_select.clone(), i));
    div()
        .id(id)
        .role(Role::TabList)
        .flex()
        .flex_none()
        .items_center()
        .h(px(SEGMENTED_HEIGHT))
        .p(px(SEGMENTED_PAD))
        .rounded(px(SEGMENTED_RADIUS))
        .bg(p.raised)
        .children(segments)
}

fn segment(
    id: impl Into<ElementId>,
    item: Segment,
    active: bool,
    on_select: OnSelect,
    index: usize,
) -> Stateful<Div> {
    let p = palette();
    let enabled = item.enabled;
    let base = div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .h_full()
        .px(px(SEGMENT_PAD_X))
        .rounded(px(SEGMENT_RADIUS))
        .text_size(px(text::BODY))
        .font_weight(theme::MEDIUM)
        .whitespace_nowrap()
        .role(Role::Tab)
        .aria_label(item.label.clone())
        .aria_selected(active)
        .children(snapshot::control("segment", &item.label, enabled))
        .child(div().min_w_0().truncate().child(item.label));
    let base = focus::control(base, Kind::Button, enabled, SEGMENT_RADIUS, 0.0)
        .when_some(item.tooltip, |b, t| b.hoverable_tooltip(tip(t)));
    let base = if active {
        base.bg(p.select).text_color(p.text_strong)
    } else {
        base.text_color(p.text_dim)
    };
    if !enabled {
        return base.opacity(theme::DISABLED_ALPHA);
    }
    base.cursor_pointer()
        .when(!active, |b| b.hover(move |s| s.text_color(p.text)))
        .on_click(move |_, window, cx| on_select(index, window, cx))
}
