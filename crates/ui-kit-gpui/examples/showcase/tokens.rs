use gpui::{AnyElement, FontWeight, Rgba, div, prelude::*, px};
use ui_kit_gpui::columns::{BAR_FOCUSED, BAR_MARKED, BAR_REST};
use ui_kit_gpui::theme::{self, Palette, palette, radius, space, stroke, text};
use ui_kit_gpui::widgets::big_value;

use crate::contrast::hex_of;
use crate::page::{block, caption, labelled_item, page, wrap_row};

const SWATCH_WIDTH: f32 = 205.0;

fn roles(p: &Palette) -> [(&'static str, Rgba, &'static str); 16] {
    [
        ("canvas", p.canvas, "Content area, ink on filled buttons"),
        ("panel", p.panel, "Title bar, panels, dialogs, row hover"),
        ("raised", p.raised, "Buttons, meter track, unfocused selection"),
        ("raised_hover", p.raised_hover, "Hovered button"),
        ("line", p.line, "Separators, panel edges, field edges"),
        ("line_strong", p.line_strong, "Focus outline, hovered edges"),
        ("select", p.select, "Focused selection, pressed button"),
        ("text", p.text, "Body text"),
        ("text_dim", p.text_dim, "Secondary text, units"),
        ("text_strong", p.text_strong, "Headings, focused row, focus ring"),
        ("accent", p.accent, "Amount: bars, meters, primary action"),
        ("danger", p.danger, "Marked, permanent delete, errors"),
        ("danger_text", p.danger_text, "Text of a marked row"),
        ("success", p.success, "Freed space"),
        ("icon", p.icon, "Folder glyph"),
        ("icon_dim", p.icon_dim, "File outline"),
    ]
}

fn swatch(name: &'static str, color: Rgba, role: &'static str) -> AnyElement {
    let p = palette();
    div()
        .flex()
        .w(px(SWATCH_WIDTH))
        .h(px(46.0))
        .rounded(px(radius::CARD))
        .border_1()
        .border_color(p.line)
        .overflow_hidden()
        .child(div().flex_none().w(px(40.0)).h_full().bg(color))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .justify_center()
                .px(px(10.0))
                .bg(p.canvas)
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .child(div().font_weight(theme::STRONG).text_color(p.text_strong).child(name))
                        .child(div().text_color(p.text_dim).child(hex_of(color))),
                )
                .child(caption(role).truncate()),
        )
        .into_any_element()
}

pub fn colour() -> AnyElement {
    let p = palette();
    let swatches = roles(p).into_iter().map(|(n, c, r)| swatch(n, c, r)).collect();
    let fill = |label: &'static str, hue: Rgba, alpha: f32| {
        labelled_item(
            format!("{label} · {alpha:.2}"),
            div()
                .w(px(220.0))
                .h(px(24.0))
                .rounded(px(radius::ROW))
                .bg(p.canvas)
                .child(div().w(px(150.0)).h_full().rounded(px(radius::ROW)).bg(theme::tint(hue, alpha))),
        )
        .into_any_element()
    };
    page(
        "Colour",
        "Sixteen roles. One hue per meaning: accent is amount, danger is removal, success is space got back.",
    )
    .child(block("Palette", Some("roles of theme::Palette"), wrap_row(swatches)))
    .child(block(
        "Fill strengths",
        Some("hue times alpha over the row background"),
        wrap_row(vec![
            fill("Share bar, resting", p.accent, BAR_REST),
            fill("Share bar, focused", p.accent, BAR_FOCUSED),
            fill("Share bar, marked", p.danger, BAR_MARKED),
        ]),
    ))
    .into_any_element()
}

pub fn typography() -> AnyElement {
    let p = palette();
    let rows: [(&str, f32, FontWeight, Rgba, &str); 8] = [
        ("Screen title", text::SCREEN_TITLE, theme::STRONG, p.text_strong, "Choose a drive to scan"),
        ("Heading", text::HEADING, theme::STRONG, p.text_strong, "Move 3 items to the Recycle Bin?"),
        ("Section", text::SECTION, theme::STRONG, p.text_strong, "Marked for removal"),
        ("Body strong", text::BODY, theme::STRONG, p.text_strong, "Downloads"),
        ("Body", text::BODY, theme::REGULAR, p.text, "Everything that is not a heading"),
        ("Row number", text::ROW_NUMBER, theme::REGULAR, p.text_strong, "4.21"),
        ("Row unit", text::ROW_UNIT, theme::REGULAR, p.text_dim, "GB"),
        ("Small", text::SMALL, theme::REGULAR, p.text_dim, "C:\\Users\\you\\Downloads"),
    ];
    let mut table = div().flex().flex_col().gap(px(8.0));
    for (role, size, weight, color, sample) in rows {
        let weight_name = if weight == theme::STRONG { "strong" } else { "regular" };
        table = table.child(
            div()
                .flex()
                .items_center()
                .gap(px(20.0))
                .child(caption(format!("{role} · {size} {weight_name}")).w(px(190.0)).flex_none())
                .child(
                    div()
                        .text_size(px(size))
                        .font_weight(weight)
                        .text_color(color)
                        .child(sample.to_owned()),
                ),
        );
    }
    let line = |label: String, size: f32, height: f32| {
        labelled_item(
            label,
            div()
                .text_size(px(size))
                .line_height(px(height))
                .bg(p.raised)
                .px(px(6.0))
                .child("Line box 4.21 GB"),
        )
        .into_any_element()
    };
    page(
        "Typography",
        "One family in two weights. Emphasis is weight and brightness, never italics or capitals.",
    )
    .child(block("Scale", Some("theme::text"), table))
    .child(block(
        "Big value and line heights",
        Some("widgets::big_value shares the number's baseline; text::LINE_BODY, LINE_SMALL centre text in the line box"),
        div()
            .flex()
            .items_end()
            .gap(px(48.0))
            .child(labelled_item("40 / 18, inspector", big_value("3.35 GB", 40.0, 18.0)))
            .child(labelled_item("64 / 26, scanning", big_value("128 GB", 64.0, 26.0)))
            .child(line(format!("body on {}", text::LINE_BODY), text::BODY, text::LINE_BODY))
            .child(line(format!("small on {}", text::LINE_SMALL), text::SMALL, text::LINE_SMALL)),
    ))
    .into_any_element()
}

pub fn spacing() -> AnyElement {
    let p = palette();
    let spacing = [
        ("Item x", space::ITEM_X),
        ("Item y", space::ITEM_Y),
        ("Button pad x", space::BUTTON_PAD_X),
        ("Button pad y", space::BUTTON_PAD_Y),
        ("Row inset x", space::ROW_INSET_X),
        ("Row inset y", space::ROW_INSET_Y),
        ("Inset pad", space::INSET_PAD),
        ("Inset pad y", space::INSET_PAD_Y),
        ("Menu margin", space::MENU_MARGIN),
        ("Menu shortcut gap", space::MENU_SHORTCUT_GAP),
        ("Window margin", space::WINDOW_MARGIN),
        ("Dialog pad", space::DIALOG_PAD),
        ("Meter height", space::METER_HEIGHT),
        ("Control height", space::CONTROL_HEIGHT),
        ("Wide button height", space::WIDE_BUTTON_HEIGHT),
    ];
    let mut bars = div().flex().flex_col().gap(px(8.0));
    for (name, v) in spacing {
        bars = bars.child(
            div()
                .flex()
                .items_center()
                .gap(px(14.0))
                .child(caption(format!("{name} · {v}")).w(px(170.0)).flex_none())
                .child(div().w(px(v * 4.0)).h(px(10.0)).rounded(px(2.0)).bg(theme::tint(p.accent, 0.6))),
        );
    }
    page("Spacing", "Every gap and height comes from theme::space.")
        .child(block(
            "Spacing",
            Some(&format!("theme::space, drawn at 4x; dialog width {}", space::DIALOG_WIDTH)),
            bars,
        ))
        .into_any_element()
}

pub fn shape() -> AnyElement {
    let p = palette();
    let radii = [
        ("Row, bar", radius::ROW),
        ("Button", radius::BUTTON),
        ("Mark", radius::MARK),
        ("Inset, tooltip", radius::INSET),
        ("Card", radius::CARD),
        ("Menu", radius::MENU),
        ("Dialog", radius::DIALOG),
        ("Meter", radius::METER),
    ];
    let corners = radii
        .into_iter()
        .map(|(name, r)| {
            labelled_item(
                format!("{name} · {r}"),
                div().size(px(64.0)).rounded(px(r)).bg(p.raised).border_1().border_color(p.line_strong),
            )
            .into_any_element()
        })
        .collect();
    let strokes = [
        ("Hairline: rules, edges", stroke::HAIRLINE),
        ("Icon: outlines, chevrons", stroke::ICON),
        ("Mark: ticks", stroke::MARK),
        ("Bold: enter arrow", stroke::BOLD),
    ]
    .into_iter()
    .map(|(name, w)| {
        labelled_item(format!("{name} · {w}"), div().w(px(160.0)).h(px(w)).bg(p.text)).into_any_element()
    })
    .collect();
    let surfaces = [("canvas", p.canvas), ("panel", p.panel), ("raised", p.raised)]
        .into_iter()
        .map(|(n, c)| {
            labelled_item(
                n,
                div().w(px(160.0)).h(px(56.0)).rounded(px(radius::CARD)).bg(c).border_1().border_color(p.line),
            )
            .into_any_element()
        })
        .collect();
    page(
        "Shape and stroke",
        "No shadows. Depth is the three surface steps canvas < panel < raised.",
    )
    .child(block("Surfaces", None, wrap_row(surfaces)))
    .child(block("Radii", Some("theme::radius"), wrap_row(corners)))
    .child(block(
        "Strokes",
        Some(&format!("theme::stroke; disabled controls at {} opacity (theme::DISABLED_ALPHA)", theme::DISABLED_ALPHA)),
        wrap_row(strokes),
    ))
    .into_any_element()
}
