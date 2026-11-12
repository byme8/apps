use gpui::{AnyElement, App, SharedString, div, prelude::*, px};
use ui_kit_gpui::icons;
use ui_kit_gpui::theme::{palette, text};
use ui_kit_gpui::widgets::{
    ValueUnit, button, key_legend, meter, primary_button, quiet_button, shortcut_button, tip,
};

use crate::page::{block, caption, labelled_item, page, wrap_row};

pub fn buttons() -> AnyElement {
    let p = palette();
    let pair = |enabled: bool| {
        let id = |name: &str| SharedString::from(format!("{name}-{enabled}"));
        wrap_row(vec![
            labelled_item(
                "primary",
                primary_button(id("primary"), "Move 3 items to Recycle Bin…", p.accent, enabled),
            )
            .into_any_element(),
            labelled_item(
                "primary, destructive",
                primary_button(id("danger"), "Delete permanently", p.danger, enabled),
            )
            .into_any_element(),
            labelled_item("default", button(id("default"), "Rescan", enabled)).into_any_element(),
            labelled_item("quiet", quiet_button(id("quiet"), "Show in Explorer", enabled))
                .into_any_element(),
        ])
    };
    page(
        "Buttons",
        "Hover and press them. An action that opens a confirmation ends with an ellipsis.",
    )
    .child(block("Enabled", Some("widgets::primary_button, button, quiet_button"), pair(true)))
    .child(block("Disabled", Some("0.5 opacity, no hover"), pair(false)))
    .child(block(
        "With shortcut",
        Some("widgets::shortcut_button: full width, key right-aligned"),
        div()
            .w(px(320.0))
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(shortcut_button("sc-mark", "Mark for removal", "Space", true))
            .child(shortcut_button("sc-delete", "Move to Recycle Bin…", "Del", true))
            .child(shortcut_button("sc-off", "Rescan folder", "F5", false)),
    ))
    .into_any_element()
}

pub fn values() -> AnyElement {
    let p = palette();
    let mut sizes = div().w(px(260.0)).flex().flex_col().gap(px(6.0));
    for s in ["512 B", "68.0 KB", "177 MB", "4.21 GB", "1.02 TB"] {
        sizes = sizes.child(
            div()
                .flex()
                .justify_between()
                .child(caption(format!("\"{s}\"")))
                .child(ValueUnit::size(s, None)),
        );
    }
    let meters = [
        ("0%", 0.0, p.accent),
        ("1%, shows the 2-point minimum", 0.01, p.accent),
        ("42%", 0.42, p.accent),
        ("78% danger", 0.78, p.danger),
        ("100% success", 1.0, p.success),
    ];
    let mut meter_list = div().w(px(360.0)).flex().flex_col().gap(px(14.0));
    for (label, frac, color) in meters {
        meter_list = meter_list.child(
            div().flex().flex_col().gap(px(6.0)).child(caption(label)).child(meter(frac, color)),
        );
    }
    page(
        "Values and meters",
        "A number and its unit are separate marks; brightness follows magnitude.",
    )
    .child(block(
        "Value with unit",
        Some("widgets::ValueUnit::size: unit in a fixed 24-point slot"),
        sizes,
    ))
    .child(block("Meter", Some("widgets::meter: 4 high, raised track"), meter_list))
    .into_any_element()
}

const GLYPHS: [(&str, char); 12] = [
    ("play", '\u{E3D0}'),
    ("stop", '\u{E46C}'),
    ("record", '\u{E3EE}'),
    ("microphone", '\u{E326}'),
    ("headphones", '\u{E2A6}'),
    ("scissors", '\u{EAE0}'),
    ("crop", '\u{E1D4}'),
    ("trash", '\u{E4A6}'),
    ("folder open", '\u{E256}'),
    ("floppy disk", '\u{E248}'),
    ("undo", '\u{E08A}'),
    ("x", '\u{E4F6}'),
];

pub fn icons(cx: &App) -> AnyElement {
    let p = palette();
    let painted = vec![
        labelled_item("folder()", icons::folder()).into_any_element(),
        labelled_item("file()", icons::file()).into_any_element(),
        labelled_item("check_badge(danger)", icons::check_badge(p.danger)).into_any_element(),
        labelled_item("chevron(line_strong)", icons::chevron(p.line_strong)).into_any_element(),
        labelled_item("enter_arrow(text_strong)", icons::enter_arrow(p.text_strong)).into_any_element(),
    ];
    let glyphs = GLYPHS
        .iter()
        .map(|&(name, code)| {
            labelled_item(
                name,
                div()
                    .size(px(40.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(5.0))
                    .bg(p.raised)
                    .child(icons::glyph(code, text::ICON, p.text, cx)),
            )
            .into_any_element()
        })
        .collect();
    let mut baseline = div().flex().items_center().gap(px(6.0)).h(px(28.0)).px(px(10.0)).bg(p.raised).rounded(px(5.0));
    for &(_, code) in &GLYPHS[..4] {
        baseline = baseline.child(icons::glyph(code, text::ICON, p.text, cx));
    }
    baseline = baseline.child(div().child("Text beside glyphs"));
    page(
        "Icons",
        "Painted icons for the file list, Phosphor glyphs for everything else.",
    )
    .child(block("Painted", Some("icons::folder, file, check_badge, chevron, enter_arrow; 16-point box"), wrap_row(painted)))
    .child(block("Phosphor glyphs", Some("icons::glyph(code, 17, colour, cx)"), wrap_row(glyphs)))
    .child(block(
        "Glyph alignment",
        Some("GLYPH_BASELINE_SHIFT lowers each glyph by 0.1 of its size; check it against the text"),
        baseline,
    ))
    .into_any_element()
}

pub fn legend() -> AnyElement {
    let p = palette();
    let hover = |id: &'static str, label: &'static str, says: &'static str| {
        div()
            .id(id)
            .px(px(12.0))
            .py(px(6.0))
            .rounded(px(5.0))
            .bg(p.raised)
            .cursor_pointer()
            .tooltip(tip(says))
            .child(label)
            .into_any_element()
    };
    page(
        "Key legend and tooltip",
        "The legend lists only keys that are not already printed on a button.",
    )
    .child(block(
        "Key legend",
        Some("widgets::key_legend"),
        key_legend(&[
            ("Up / Down", "Move in the column"),
            ("Right / Enter", "Open the folder"),
            ("Left", "Back to the parent"),
            ("Ctrl+S", "Change the sort order"),
            ("Shift+Del", "Delete permanently"),
        ]),
    ))
    .child(block(
        "Tooltip",
        Some("widgets::tip; hover the chips"),
        wrap_row(vec![
            hover("tip-1", "Rescan", "Scan the whole tree again"),
            hover("tip-2", "Path segment", "Show this folder"),
        ]),
    ))
    .into_any_element()
}
