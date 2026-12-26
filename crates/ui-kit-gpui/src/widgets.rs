use gpui::{
    Div, ElementId, FontWeight, IntoElement, ParentElement, Rgba, Role, SharedString, Stateful,
    Styled, div, prelude::*, px,
};

use crate::elevation;
use crate::focus::{self, Kind};
pub use crate::segmented::{Segment, segmented, toggle_button};
use crate::snapshot;
use crate::theme::{self, layout, palette, radius, space, stroke, text};
pub use crate::tip_above::{TIP_ABOVE_GAP, TIP_LEFT_GAP, tip_above, tip_left};
pub use crate::tip_text::{TIP_MAX_WIDTH, Tip, tip};
pub use crate::widgets_meter::{METER_MIN_FILL, RULE_GAP, RULE_HEIGHT, meter, ruled_meter};
pub use crate::widgets_round::{Round, pill_button, round_button};

pub const KEYCAP_SIZE: f32 = 20.0;
pub const KEYCAP_PAD_X: f32 = 4.0;
pub const KEYCAP_GAP: f32 = 4.0;
const KEYCAP_FILL: f32 = 0.07;

pub fn keycap(key: impl Into<SharedString>) -> Div {
    let p = palette();
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(px(KEYCAP_SIZE))
        .min_w(px(KEYCAP_SIZE))
        .px(px(KEYCAP_PAD_X))
        .bg(theme::tint(p.text, KEYCAP_FILL))
        .rounded(px(radius::MARK))
        .text_size(px(text::SMALL))
        .line_height(px(text::LINE_SMALL))
        .font_weight(theme::MEDIUM)
        .text_color(p.text_dim)
        .whitespace_nowrap()
        .child(key.into())
}

pub fn keycaps(keys: &str) -> Div {
    let mut row = div().flex().flex_none().items_center().gap(px(KEYCAP_GAP));
    if keys.split('+').any(str::is_empty) {
        return row.child(keycap(keys.to_owned()));
    }
    for key in keys.split('+') {
        row = row.child(keycap(key.to_owned()));
    }
    row
}

pub struct ValueUnit {
    pub number: SharedString,
    pub unit: SharedString,
    pub number_color: Rgba,
    pub unit_color: Rgba,
    pub unit_slot: f32,
    pub unit_gap: f32,
}

pub const UNIT_GAP: f32 = 5.0;

impl ValueUnit {
    pub fn size(text: &str, color: Option<Rgba>) -> Self {
        let (number, unit) = theme::split_size(text);
        Self {
            number: number.to_owned().into(),
            unit: unit.to_owned().into(),
            number_color: color.unwrap_or_else(|| theme::size_color(unit)),
            unit_color: color.unwrap_or(palette().text_dim),
            unit_slot: layout::UNIT_SLOT,
            unit_gap: UNIT_GAP,
        }
    }
}

impl IntoElement for ValueUnit {
    type Element = Div;

    fn into_element(self) -> Div {
        div()
            .flex()
            .flex_none()
            .items_center()
            .whitespace_nowrap()
            .child(
                div()
                    .text_size(px(text::ROW_NUMBER))
                    .text_color(self.number_color)
                    .child(self.number),
            )
            .child(
                div()
                    .w(px(self.unit_slot))
                    .when(self.unit_slot > 0.0, |d| d.pl(px(self.unit_gap)))
                    .text_size(px(text::ROW_UNIT))
                    .text_color(self.unit_color)
                    .child(self.unit),
            )
    }
}

const GPUI_LINE_HEIGHT: f32 = std::f32::consts::GOLDEN_RATIO;
const BIG_VALUE_GAP: f32 = 0.16;

pub fn big_value_gap(number_size: f32) -> f32 {
    number_size * BIG_VALUE_GAP
}

// BUG: gpui's metric descent sign differs from the painted line layout on Windows; see theme::baseline_from_top.
pub fn big_value(text: &str, number_size: f32, unit_size: f32) -> Div {
    let (number, unit) = theme::split_size(text);
    let line = number_size * GPUI_LINE_HEIGHT;
    let drop = theme::baseline_from_top(theme::STRONG, number_size, line)
        - theme::baseline_from_top(theme::REGULAR, unit_size, line);
    div()
        .flex()
        .items_start()
        .gap(px(big_value_gap(number_size)))
        .whitespace_nowrap()
        .child(
            div()
                .text_size(px(number_size))
                .line_height(px(line))
                .font_weight(theme::STRONG)
                .text_color(palette().text_strong)
                .child(number.to_owned()),
        )
        .child(
            div()
                .relative()
                .top(px(drop))
                .text_size(px(unit_size))
                .line_height(px(line))
                .text_color(palette().text_dim)
                .child(unit.to_owned()),
        )
}

pub fn value_pair(
    number: impl Into<SharedString>,
    unit: impl Into<SharedString>,
    number_size: f32,
    weight: FontWeight,
) -> Div {
    let unit = unit.into();
    let line = number_size * GPUI_LINE_HEIGHT;
    let drop = theme::baseline_from_top(weight, number_size, line)
        - theme::baseline_from_top(theme::REGULAR, text::ROW_UNIT, line);
    div()
        .flex()
        .items_start()
        .gap(px(big_value_gap(number_size)))
        .whitespace_nowrap()
        .child(
            div()
                .text_size(px(number_size))
                .line_height(px(line))
                .font_weight(weight)
                .child(number.into()),
        )
        .when(!unit.is_empty(), |d| {
            d.child(
                div()
                    .relative()
                    .top(px(drop))
                    .text_size(px(text::ROW_UNIT))
                    .line_height(px(line))
                    .font_weight(theme::REGULAR)
                    .text_color(palette().text_dim)
                    .child(unit),
            )
        })
}

fn frame(id: impl Into<ElementId>, enabled: bool) -> Stateful<Div> {
    frame_with(id, enabled, radius::BUTTON, 1.0)
}

pub(crate) fn frame_with(
    id: impl Into<ElementId>,
    enabled: bool,
    radius: f32,
    border: f32,
) -> Stateful<Div> {
    let base = div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(px(space::CONTROL_HEIGHT))
        .px(px(space::CONTROL_PAD_X))
        .rounded(px(radius))
        .border(px(border))
        .border_color(theme::tint(palette().line_strong, 0.0))
        .text_size(px(text::CONTROL))
        .font_weight(theme::MEDIUM)
        .whitespace_nowrap();
    let base = focus::control(base, Kind::Button, enabled, radius, border);
    if enabled {
        base.cursor_pointer()
    } else {
        base.opacity(theme::DISABLED_ALPHA)
    }
}

pub(crate) fn label(text: impl Into<SharedString>) -> Div {
    div().min_w_0().truncate().child(text.into())
}

pub const PRIMARY_PRESS_DARKEN: f32 = 0.25;
pub const PRESSED_TEXT_CONTRAST: f32 = 4.5;
const PRESS_STEPS: u16 = 25;

pub fn pressed_fill(fill: Rgba, text: Rgba) -> Rgba {
    let black = Rgba {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: fill.a,
    };
    let toward = if theme::contrast(text, black) < theme::contrast(fill, black) {
        text
    } else {
        black
    };
    let moved = |toward: Rgba| {
        (0..=PRESS_STEPS)
            .rev()
            .map(|i| {
                theme::lerp(
                    fill,
                    toward,
                    PRIMARY_PRESS_DARKEN * f32::from(i) / f32::from(PRESS_STEPS),
                )
            })
            .find(|c| theme::contrast(*c, text) >= PRESSED_TEXT_CONTRAST)
            .unwrap_or(fill)
    };
    let pressed = moved(toward);
    if pressed == fill {
        moved(text)
    } else {
        pressed
    }
}

pub fn hovered_fill(fill: Rgba, text: Rgba, toward: Rgba) -> Rgba {
    let faded = theme::lerp(fill, toward, PRIMARY_HOVER_FADE);
    if theme::contrast(faded, text) >= PRESSED_TEXT_CONTRAST {
        return faded;
    }
    let (black, white) = (theme::hex(0x000000), theme::hex(0xFFFFFF));
    let away = if theme::contrast(text, black) > theme::contrast(text, white) {
        black
    } else {
        white
    };
    theme::lerp(fill, away, PRIMARY_HOVER_FADE)
}

pub fn primary_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    fill: Rgba,
    enabled: bool,
) -> Stateful<Div> {
    let p = palette();
    let fill = if fill == p.accent { p.primary } else { fill };
    let label = label.into();
    let b = frame(id, enabled)
        .children(snapshot::control("primary button", &label, enabled))
        .child(self::label(label));
    filled_states(b, fill, enabled)
}

pub(crate) fn filled_states(b: Stateful<Div>, fill: Rgba, enabled: bool) -> Stateful<Div> {
    let p = palette();
    if enabled {
        let hovered = hovered_fill(fill, p.on_fill, p.canvas);
        let pressed = pressed_fill(fill, p.on_fill);
        b.bg(fill)
            .border_color(fill)
            .text_color(p.on_fill)
            .shadow(elevation::filled(fill))
            .hover(move |s| s.bg(hovered).border_color(hovered))
            .active(move |s| {
                s.bg(pressed)
                    .border_color(pressed)
                    .shadow(elevation::filled_pressed())
            })
    } else {
        let off = DisabledFill::of(p);
        b.bg(off.fill).border_color(off.edge).text_color(off.label)
    }
}

pub const ROW_ACTION_HEIGHT: f32 = 22.0;

pub fn row_action(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    enabled: bool,
) -> Stateful<Div> {
    let p = palette();
    let label = label.into();
    let base = div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(px(ROW_ACTION_HEIGHT))
        .px(px(space::ITEM_X))
        .rounded(px(radius::MARK))
        .text_size(px(text::SMALL))
        .font_weight(theme::MEDIUM)
        .whitespace_nowrap()
        .children(snapshot::control("row action", &label, enabled))
        .child(self::label(label));
    let b = focus::control(base, Kind::Button, enabled, radius::MARK, 0.0);
    if !enabled {
        let off = DisabledFill::of(p);
        return b
            .opacity(theme::DISABLED_ALPHA)
            .bg(off.fill)
            .text_color(off.label);
    }
    let hovered = hovered_fill(p.primary, p.on_fill, p.canvas);
    let pressed = pressed_fill(p.primary, p.on_fill);
    b.cursor_pointer()
        .bg(p.primary)
        .text_color(p.on_fill)
        .hover(move |s| s.bg(hovered))
        .active(move |s| s.bg(pressed))
}

#[derive(Clone, Copy, Debug)]
pub struct DisabledFill {
    pub fill: Rgba,
    pub edge: Rgba,
    pub label: Rgba,
}

impl DisabledFill {
    pub fn of(p: &theme::Palette) -> Self {
        Self {
            fill: p.raised,
            edge: p.line,
            label: p.text_dim,
        }
    }
}

pub const PRIMARY_HOVER_FADE: f32 = 0.10;

pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    enabled: bool,
) -> Stateful<Div> {
    let label = label.into();
    outlined(frame(id, enabled), enabled)
        .children(snapshot::control("button", &label, enabled))
        .child(self::label(label))
}

fn outlined(b: Stateful<Div>, enabled: bool) -> Stateful<Div> {
    let p = palette();
    if !enabled {
        return b.border_color(p.line).text_color(p.text_dim);
    }
    b.bg(p.control)
        .border_color(p.control_line)
        .text_color(p.text)
        .shadow(elevation::control())
        .hover(|s| s.bg(theme::outlined_hover()))
        .active(move |s| s.bg(p.control_active).text_color(p.text_strong))
}

fn ghost_states(b: Stateful<Div>) -> Stateful<Div> {
    let p = palette();
    b.hover(move |s| s.bg(theme::quiet_hover()).text_color(p.text_strong))
        .active(move |s| s.bg(p.control_active).text_color(p.text_strong))
}

pub fn card() -> Div {
    let p = palette();
    div()
        .flex()
        .flex_col()
        .rounded(px(radius::CARD))
        .border_1()
        .border_color(p.line)
        .bg(p.popover)
        .shadow(elevation::card())
}

pub fn shortcut_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    key: impl Into<SharedString>,
    enabled: bool,
) -> Stateful<Div> {
    let label = label.into();
    outlined(frame(id, enabled), enabled)
        .w_full()
        .h(px(space::WIDE_BUTTON_HEIGHT))
        .justify_between()
        .gap(px(space::ITEM_X))
        .children(snapshot::control("shortcut button", &label, enabled))
        .child(self::label(label))
        .child(keycaps(&key.into()))
}

pub const ICON_BUTTON_WIDTH: f32 = space::CONTROL_HEIGHT;
pub const DIVIDER_HEIGHT: f32 = 18.0;

pub fn icon_button(
    id: impl Into<ElementId>,
    glyph: char,
    color: Option<Rgba>,
    enabled: bool,
) -> Stateful<Div> {
    let p = palette();
    let mark = div()
        .font_family(theme::icon_family())
        .text_size(px(text::ICON))
        .line_height(px(text::ICON))
        .when_some(color, |d, c| d.text_color(c))
        .child(SharedString::from(glyph.to_string()));
    let b = frame(id, enabled)
        .w(px(ICON_BUTTON_WIDTH))
        .px_0()
        .text_color(p.icon)
        .children(snapshot::control(
            "icon button",
            &format!("U+{:04X}", glyph as u32),
            enabled,
        ))
        .child(mark)
        .role(Role::Button);
    if enabled { ghost_states(b) } else { b }
}

pub fn divider() -> Div {
    div()
        .flex_none()
        .w(px(stroke::HAIRLINE))
        .h(px(DIVIDER_HEIGHT))
        .bg(palette().line)
}

pub fn quiet_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    enabled: bool,
) -> Stateful<Div> {
    let label = label.into();
    quiet_frame(id, enabled)
        .children(snapshot::control("quiet button", &label, enabled))
        .child(self::label(label))
}

fn quiet_frame(id: impl Into<ElementId>, enabled: bool) -> Stateful<Div> {
    let p = palette();
    let b = div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(QUIET_GLYPH_GAP))
        .h(px(space::CONTROL_HEIGHT))
        .px(px(space::BUTTON_PAD_X))
        .rounded(px(radius::BUTTON))
        .text_size(px(text::CONTROL))
        .font_weight(theme::MEDIUM)
        .text_color(p.text_dim)
        .whitespace_nowrap();
    let b = focus::control(b, Kind::Button, enabled, radius::BUTTON, 0.0);
    if enabled {
        ghost_states(b.cursor_pointer())
    } else {
        b.opacity(theme::DISABLED_ALPHA)
    }
}

pub const QUIET_GLYPH_GAP: f32 = 6.0;

pub fn quiet_glyph_button(
    id: impl Into<ElementId>,
    glyph: char,
    label: impl Into<SharedString>,
    enabled: bool,
) -> Stateful<Div> {
    let mark = div()
        .flex_none()
        .font_family(theme::icon_family())
        .text_size(px(text::CONTROL))
        .line_height(px(text::CONTROL))
        .child(SharedString::from(glyph.to_string()));
    let label = label.into();
    quiet_frame(id, enabled)
        .children(snapshot::control("quiet button", &label, enabled))
        .child(mark)
        .child(self::label(label))
}

pub const TIP_PAD_Y: f32 = 4.0;

pub fn tip_surface() -> Div {
    let p = palette();
    div()
        .px(px(space::ITEM_X))
        .py(px(TIP_PAD_Y))
        .bg(p.popover)
        .border_1()
        .border_color(crate::menu::edge())
        .rounded(px(radius::TIP))
        .shadow(elevation::tip())
        .text_size(px(text::SMALL))
        .line_height(px(text::LINE_SMALL))
        .text_color(p.text)
        .whitespace_nowrap()
}

pub fn labelled(element: Stateful<Div>, label: impl Into<SharedString>) -> Stateful<Div> {
    labelled_as(element, Role::Button, label)
}

pub fn labelled_as(
    element: Stateful<Div>,
    role: Role,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    element.role(role).aria_label(label)
}

pub const LEGEND_ROW_GAP: f32 = 3.0;
pub const LEGEND_COLUMN_GAP: f32 = 14.0;

pub fn key_legend(keys: &[(&str, &str)]) -> Div {
    let cell = |s: &str, color: Rgba| {
        div()
            .min_h(px(text::LINE_SMALL))
            .line_height(px(text::LINE_SMALL))
            .text_size(px(text::SMALL))
            .text_color(color)
            .whitespace_nowrap()
            .child(s.to_owned())
    };
    let p = palette();
    let mut names = div().flex().flex_col().gap(px(LEGEND_ROW_GAP));
    let mut meanings = div().flex().flex_col().gap(px(LEGEND_ROW_GAP));
    for (key, does) in keys {
        names = names.child(cell(key, p.text));
        meanings = meanings.child(cell(does, p.text_dim));
    }
    div()
        .flex()
        .gap(px(LEGEND_COLUMN_GAP))
        .child(names)
        .child(meanings)
}
