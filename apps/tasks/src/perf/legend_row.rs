use gpui::{AnyElement, Div, Role, SharedString, Stateful, div, prelude::*, px};
use ui_kit_gpui::icons;
use ui_kit_gpui::theme::{self, palette, radius, stroke, text};
use ui_kit_gpui::widgets::{UNIT_GAP, ValueUnit};

use super::legend::{
    COUNT_WIDTH, LEGEND_GAP, LEGEND_INDENT, LEGEND_PAD_X, LEGEND_ROW_HEIGHT, LEGEND_SWATCH,
    SHARE_WIDTH, SIZE_WIDTH,
};
use super::units::Unit;

fn cell(width: f32, content: String, lit: bool) -> Div {
    let p = palette();
    div()
        .flex_none()
        .w(px(width))
        .flex()
        .justify_end()
        .text_color(if lit { p.text } else { p.text_dim })
        .child(content)
}

fn value_cell(width: f32, content: &str, unit_slot: f32, lit: bool) -> Div {
    let p = palette();
    let (number, unit) = theme::split_size(content);
    div()
        .flex_none()
        .w(px(width))
        .flex()
        .justify_end()
        .when(!content.is_empty(), |d| {
            d.child(ValueUnit {
                number: number.to_owned().into(),
                unit: unit.to_owned().into(),
                number_color: if lit { p.text } else { p.text_dim },
                unit_color: p.text_dim,
                unit_slot,
                unit_gap: UNIT_GAP,
            })
        })
}

pub struct Line {
    pub name: SharedString,
    pub count: String,
    pub bytes: u64,
    pub share: Option<String>,
}

pub fn line_row(
    id: (&'static str, usize),
    depth: usize,
    lead: Vec<AnyElement>,
    l: Line,
    unit: Unit,
    lit: bool,
) -> Stateful<Div> {
    let p = palette();
    let amount = unit.raw_text(l.bytes);
    let label = format!("{}, {}, {amount}", l.name, l.count);
    div()
        .id(id)
        .role(Role::ListItem)
        .aria_label(label)
        .flex()
        .items_center()
        .gap(px(LEGEND_GAP))
        .h(px(LEGEND_ROW_HEIGHT))
        .px(px(LEGEND_PAD_X))
        .pl(px(LEGEND_PAD_X + depth as f32 * LEGEND_INDENT))
        .rounded(px(radius::ROW))
        .text_size(px(text::SMALL))
        .children(lead)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(if lit { p.text_strong } else { p.text })
                .child(l.name),
        )
        .child(cell(COUNT_WIDTH, l.count, lit))
        .child(value_cell(SIZE_WIDTH, &amount, unit.unit_slot(), lit))
        .child(value_cell(
            SHARE_WIDTH,
            &l.share.unwrap_or_default(),
            Unit::Percent.unit_slot(),
            lit,
        ))
}

fn heading(width: f32, content: &'static str) -> Div {
    div()
        .flex_none()
        .w(px(width))
        .overflow_hidden()
        .flex()
        .justify_end()
        .child(div().min_w_0().truncate().child(content))
}

pub fn header_row(measure: &'static str) -> Div {
    let p = palette();
    div()
        .flex()
        .items_center()
        .gap(px(LEGEND_GAP))
        .h(px(LEGEND_ROW_HEIGHT))
        .px(px(LEGEND_PAD_X))
        .border_b(px(stroke::HAIRLINE))
        .border_color(p.line)
        .text_size(px(text::SMALL))
        .font_weight(theme::MEDIUM)
        .text_color(p.text_dim)
        .child(div().flex_none().size(px(icons::ICON_BOX)))
        .child(div().flex_none().w(px(LEGEND_SWATCH)))
        .child(div().flex_1().min_w_0().truncate().child("Application"))
        .child(heading(COUNT_WIDTH, "Processes"))
        .child(heading(SIZE_WIDTH, measure))
        .child(heading(SHARE_WIDTH, "Share"))
}
