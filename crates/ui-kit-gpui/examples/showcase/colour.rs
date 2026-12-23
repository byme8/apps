use gpui::{AnyElement, Div, Rgba, div, prelude::*, px};
use ui_kit_gpui::theme::{self, Fills, Palette, SeriesColors, palette, radius};

use crate::app_theme::{LIGHT_PALETTE, PALETTE};
use crate::contrast::hex_of;
use crate::page::{block, caption, page};

const ROLE_WIDTH: f32 = 120.0;
const CELL_WIDTH: f32 = 190.0;
const BAR_TRACK: f32 = 150.0;
const ROW_HEIGHT: f32 = 34.0;

fn roles(p: &Palette) -> [(&'static str, Rgba, &'static str); 27] {
    [
        ("canvas", p.canvas, "Content area"),
        ("sidebar", p.sidebar, "Side columns, title and status bars"),
        ("panel", p.panel, "Table headers, code blocks"),
        ("popover", p.popover, "Cards, menus, dialogs, tooltips"),
        ("raised", p.raised, "Meter track, chips, key caps"),
        ("raised_hover", p.raised_hover, "Pressed raised surface"),
        ("line", p.line, "Separators, card edges"),
        ("line_strong", p.line_strong, "Checkbox edges, chevrons"),
        ("select", p.select, "Selection"),
        ("select_text", p.select_text, "Selected text"),
        ("text", p.text, "Body text"),
        ("text_dim", p.text_dim, "Secondary text, units"),
        ("text_strong", p.text_strong, "Headings, focused row"),
        ("accent", p.accent, "Amount, links, work in progress"),
        ("primary", p.primary, "Primary action, focus, checked box"),
        ("danger", p.danger, "Marked, permanent delete, errors"),
        ("danger_text", p.danger_text, "Text of a marked row"),
        ("success", p.success, "Freed space, finished work"),
        ("modified", p.modified, "Changed, waiting for permission"),
        ("asking", p.asking, "A question to the person"),
        ("icon", p.icon, "Folder glyph"),
        ("icon_dim", p.icon_dim, "File outline"),
        ("on_fill", p.on_fill, "Ink on primary and danger fills"),
        ("control", p.control, "Buttons, fields, selects"),
        ("control_hover", p.control_hover, "Hovered control or row"),
        ("control_active", p.control_active, "Pressed control"),
        ("control_line", p.control_line, "Edges of controls"),
    ]
}

type Hue = fn(&Palette, &SeriesColors) -> Rgba;

fn fills(f: &Fills) -> [(&'static str, f32, Hue); 12] {
    [
        ("column_bar_rest", f.column_bar_rest, |p, _| p.accent),
        ("column_bar_focused", f.column_bar_focused, |p, _| p.accent),
        ("column_bar_marked", f.column_bar_marked, |p, _| p.danger),
        ("graph_fill", f.graph_fill, |p, _| p.accent),
        ("stacked_fill", f.stacked_fill, |_, s| s.color(0)),
        ("stacked_highlight", f.stacked_highlight, |_, s| s.color(0)),
        ("stacked_dim", f.stacked_dim, |_, s| s.color(0)),
        ("stacked_dim_edge", f.stacked_dim_edge, |_, s| s.color(0)),
        ("scrollbar_track", f.scrollbar_track, |p, _| p.panel),
        ("window_outline", f.window_outline, |p, _| p.line_strong),
        ("menu_edge", f.menu_edge, |p, _| p.line_strong),
        ("dialog_backdrop", f.dialog_backdrop, |_, _| Rgba {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 1.0,
        }),
    ]
}

fn cell(on: &Palette) -> Div {
    div()
        .flex_none()
        .w(px(CELL_WIDTH))
        .h(px(ROW_HEIGHT - 6.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .px(px(8.0))
        .rounded(px(radius::ROW))
        .bg(on.canvas)
        .border_1()
        .border_color(on.line)
}

fn swatch(on: &Palette, color: Rgba) -> Div {
    cell(on)
        .child(
            div()
                .flex_none()
                .size(px(18.0))
                .rounded(px(radius::MARK))
                .bg(color)
                .border_1()
                .border_color(on.line),
        )
        .child(div().text_color(on.text).child(hex_of(color)))
}

fn bar(on: &Palette, hue: Rgba, alpha: f32) -> Div {
    cell(on)
        .child(
            div()
                .flex_none()
                .w(px(BAR_TRACK * 0.6))
                .h(px(14.0))
                .rounded(px(radius::ROW))
                .bg(theme::tint(hue, alpha)),
        )
        .child(div().text_color(on.text).child(format!("{alpha:.2}")))
}

fn row(name: &'static str, dark: Div, light: Div, note: Option<&'static str>) -> AnyElement {
    let p = palette();
    div()
        .flex()
        .items_center()
        .gap(px(12.0))
        .h(px(ROW_HEIGHT))
        .child(
            div()
                .flex_none()
                .w(px(ROLE_WIDTH + 30.0))
                .text_color(p.text_strong)
                .child(name),
        )
        .child(dark)
        .child(light)
        .when_some(note, |d, n| d.child(caption(n).truncate()))
        .into_any_element()
}

fn header() -> AnyElement {
    let label = |s: &'static str| caption(s).flex_none().w(px(CELL_WIDTH));
    div()
        .flex()
        .gap(px(12.0))
        .child(div().flex_none().w(px(ROLE_WIDTH + 30.0)))
        .child(label("Dark"))
        .child(label("Light"))
        .into_any_element()
}

pub fn colour() -> AnyElement {
    let (d, l) = (&PALETTE, &LIGHT_PALETTE);
    let mut table = div().flex().flex_col().child(header());
    for ((name, dc, note), (_, lc, _)) in roles(d).into_iter().zip(roles(l)) {
        table = table.child(row(name, swatch(d, dc), swatch(l, lc), Some(note)));
    }
    let (ds, ls) = (&SeriesColors::DARK, &SeriesColors::LIGHT);
    let mut strengths = div().flex().flex_col().child(header());
    for ((name, da, hue), (_, la, _)) in fills(&Fills::DARK).into_iter().zip(fills(&Fills::LIGHT)) {
        strengths = strengths.child(row(
            name,
            bar(d, hue(d, ds), da),
            bar(l, hue(l, ls), la),
            None,
        ));
    }
    page(
        "Colour",
        "The palette roles in a dark and a light mode. One hue per meaning: accent is amount, danger is removal, success is space got back.",
    )
    .child(block("Palette", Some("roles of theme::Palette, each mode on its own canvas"), table))
    .child(block(
        "Fill strengths",
        Some("theme::Fills::DARK and LIGHT: hue times alpha over the mode's canvas"),
        strengths,
    ))
    .into_any_element()
}
