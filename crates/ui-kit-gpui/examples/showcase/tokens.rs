use gpui::{AnyElement, FontWeight, Rgba, div, prelude::*, px};
use ui_kit_gpui::columns::{BAR_FOCUSED, BAR_MARKED, BAR_REST};
use ui_kit_gpui::theme::{self, Palette, palette, radius, space, text};
use ui_kit_gpui::widgets::big_value;

use crate::page::{block, caption, labelled_item, page, wrap_row};

fn roles(p: &Palette) -> [(&'static str, Rgba, &'static str); 16] {
    [
        ("canvas", p.canvas, "Content area, ink on filled buttons"),
        ("panel", p.panel, "Title bar, panels, dialogs, row hover"),
        ("raised", p.raised, "Buttons, meter track, unfocused selection"),
        ("raised_hover", p.raised_hover, "Hovered button"),
        ("line", p.line, "Separators, panel edges"),
        ("line_strong", p.line_strong, "Focus outline, hovered edges"),
        ("select", p.select, "Focused selection, pressed button"),
        ("text", p.text, "Body text"),
        ("text_dim", p.text_dim, "Secondary text, units"),
        ("text_strong", p.text_strong, "Headings, focused row"),
        ("accent", p.accent, "Amount: bars, meters, primary action"),
        ("danger", p.danger, "Marked, permanent delete, errors"),
        ("danger_text", p.danger_text, "Text of a marked row"),
        ("success", p.success, "Freed space"),
        ("icon", p.icon, "Folder glyph"),
        ("icon_dim", p.icon_dim, "File outline"),
    ]
}

fn hex_of(c: Rgba) -> String {
    let b = |v: f32| (v * 255.0).round() as u8;
    format!("#{:02X}{:02X}{:02X}", b(c.r), b(c.g), b(c.b))
}

fn luminance(c: Rgba) -> f32 {
    let lin = |v: f32| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
}

fn contrast(a: Rgba, b: Rgba) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

fn swatch(name: &'static str, color: Rgba, role: &'static str) -> AnyElement {
    let p = palette();
    div()
        .flex()
        .flex_col()
        .w(px(190.0))
        .rounded(px(radius::CARD))
        .border_1()
        .border_color(p.line)
        .overflow_hidden()
        .child(div().h(px(40.0)).bg(color))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .p(px(10.0))
                .bg(p.canvas)
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .child(div().font_weight(theme::STRONG).text_color(p.text_strong).child(name))
                        .child(div().text_color(p.text_dim).child(hex_of(color))),
                )
                .child(caption(role)),
        )
        .into_any_element()
}

fn contrast_row(fg: (&str, Rgba), bg: (&str, Rgba), min: f32) -> AnyElement {
    let p = palette();
    let ratio = contrast(fg.1, bg.1);
    let (verdict, color) = if ratio >= 7.0 {
        ("AAA", p.success)
    } else if ratio >= min {
        ("AA", p.success)
    } else {
        ("below", p.danger)
    };
    div()
        .flex()
        .items_center()
        .gap(px(14.0))
        .h(px(34.0))
        .child(
            div()
                .flex_none()
                .w(px(120.0))
                .h(px(26.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius::BUTTON))
                .bg(bg.1)
                .text_color(fg.1)
                .child("Sample 4.2 GB"),
        )
        .child(div().w(px(280.0)).child(format!("{} on {}", fg.0, bg.0)))
        .child(div().w(px(60.0)).text_color(p.text_strong).child(format!("{ratio:.1}")))
        .child(div().text_color(color).child(verdict))
        .into_any_element()
}

pub fn colour() -> AnyElement {
    let p = palette();
    let swatches = roles(p).into_iter().map(|(n, c, r)| swatch(n, c, r)).collect();
    let pairs = [
        (("text", p.text), ("canvas", p.canvas), 4.5),
        (("text", p.text), ("select", p.select), 4.5),
        (("text_dim", p.text_dim), ("panel", p.panel), 4.5),
        (("text_dim", p.text_dim), ("raised", p.raised), 4.5),
        (("canvas", p.canvas), ("accent", p.accent), 4.5),
        (("canvas", p.canvas), ("danger", p.danger), 4.5),
        (("danger", p.danger), ("panel", p.panel), 4.5),
        (("success", p.success), ("panel", p.panel), 4.5),
        (("line_strong", p.line_strong), ("canvas", p.canvas), 3.0),
        (("icon_dim", p.icon_dim), ("canvas", p.canvas), 3.0),
    ];
    let mut table = div().flex().flex_col();
    for (fg, bg, min) in pairs {
        table = table.child(contrast_row(fg, bg, min));
    }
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
        "Contrast",
        Some("WCAG ratio, computed from the palette at run time"),
        table,
    ))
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
    let mut table = div().flex().flex_col().gap(px(14.0));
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
    page(
        "Typography",
        "One family in two weights. Emphasis is weight and brightness, never italics or capitals.",
    )
    .child(block("Scale", Some("theme::text"), table))
    .child(block(
        "Big value",
        Some("widgets::big_value: the unit shares the number's baseline"),
        div()
            .flex()
            .items_end()
            .gap(px(48.0))
            .child(labelled_item("40 / 18, inspector", big_value("3.35 GB", 40.0, 18.0)))
            .child(labelled_item("64 / 26, scanning", big_value("128 GB", 64.0, 26.0))),
    ))
    .into_any_element()
}

pub fn shape() -> AnyElement {
    let p = palette();
    let radii = [
        ("Row, bar", radius::ROW),
        ("Button", radius::BUTTON),
        ("Inset", radius::INSET),
        ("Card, menu", radius::CARD),
        ("Dialog", radius::DIALOG),
        ("Meter", radius::METER),
    ];
    let corners = radii
        .into_iter()
        .map(|(name, r)| {
            labelled_item(
                format!("{name} · {r}"),
                div().size(px(72.0)).rounded(px(r)).bg(p.raised).border_1().border_color(p.line_strong),
            )
            .into_any_element()
        })
        .collect();
    let spacing = [
        ("Item x", space::ITEM_X),
        ("Item y", space::ITEM_Y),
        ("Button pad x", space::BUTTON_PAD_X),
        ("Button pad y", space::BUTTON_PAD_Y),
        ("Row inset x", space::ROW_INSET_X),
        ("Menu margin", space::MENU_MARGIN),
        ("Window margin", space::WINDOW_MARGIN),
        ("Dialog pad", space::DIALOG_PAD),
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
    let surfaces = [("canvas", p.canvas), ("panel", p.panel), ("raised", p.raised)]
        .into_iter()
        .map(|(n, c)| {
            labelled_item(
                n,
                div().w(px(160.0)).h(px(64.0)).rounded(px(radius::CARD)).bg(c).border_1().border_color(p.line),
            )
            .into_any_element()
        })
        .collect();
    page(
        "Spacing and shape",
        "No shadows. Depth is the three surface steps canvas < panel < raised.",
    )
    .child(block("Surfaces", None, wrap_row(surfaces)))
    .child(block("Radii", Some("theme::radius"), wrap_row(corners)))
    .child(block("Spacing", Some("theme::space, drawn at 4x"), bars))
    .into_any_element()
}
