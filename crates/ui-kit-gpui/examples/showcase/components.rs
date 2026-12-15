use gpui::{AnyElement, App, SharedString, div, prelude::*, px};
use ui_kit_gpui::theme::{palette, text};
use ui_kit_gpui::widgets::{
    TIP_PAD_Y, ValueUnit, button, icon_button, key_legend, labelled, meter, primary_button,
    quiet_button, quiet_glyph_button, row_action, shortcut_button, tip, tip_surface,
};
use ui_kit_gpui::{glyph, icons};

use crate::page::{block, caption, labelled_item, page, wrap_row};

pub fn buttons() -> AnyElement {
    let p = palette();
    let row = |enabled: bool| {
        let id = |name: &str| SharedString::from(format!("{name}-{enabled}"));
        wrap_row(vec![
            labelled_item(
                "primary",
                primary_button(
                    id("primary"),
                    "Move 3 items to Recycle Bin…",
                    p.accent,
                    enabled,
                ),
            )
            .into_any_element(),
            labelled_item(
                "primary, destructive",
                primary_button(id("danger"), "Delete permanently", p.danger, enabled),
            )
            .into_any_element(),
            labelled_item("default", button(id("default"), "Rescan", enabled)).into_any_element(),
            labelled_item("row action", row_action(id("row-action"), "Send", enabled))
                .into_any_element(),
            labelled_item(
                "quiet",
                quiet_button(id("quiet"), "Show in Explorer", enabled),
            )
            .into_any_element(),
            labelled_item(
                "quiet with glyph",
                quiet_glyph_button(
                    id("quiet-glyph"),
                    glyph::SHIELD,
                    "Restart as administrator",
                    enabled,
                ),
            )
            .into_any_element(),
            labelled_item(
                "icon",
                labelled(
                    icon_button(id("icon"), glyph::TRASH, None, enabled)
                        .hoverable_tooltip(tip("Delete  Del")),
                    "Delete",
                ),
            )
            .into_any_element(),
        ])
    };
    let narrow = div()
        .w(px(150.0))
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(button("long-label", "Move everything to the Recycle Bin", true).w_full())
        .child(caption(
            "a label wider than its button is cut with an ellipsis",
        ));
    page(
        "Buttons",
        "Hover and press them; press Tab to walk the focus ring. An action that opens a confirmation ends with an ellipsis.",
    )
    .child(block(
        "Enabled",
        Some("widgets::primary_button, button, row_action, quiet_button, quiet_glyph_button, icon_button"),
        row(true),
    ))
    .child(block("Disabled", Some("theme::DISABLED_ALPHA opacity, no hover, no Tab stop"), row(false)))
    .child(block(
        "With shortcut, and truncation",
        Some("widgets::shortcut_button: full width, key right-aligned"),
        div()
            .flex()
            .gap(px(40.0))
            .child(
                div()
                    .w(px(320.0))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(shortcut_button("sc-mark", "Mark for removal", "Space", true))
                    .child(shortcut_button("sc-delete", "Move to Recycle Bin…", "Del", true))
                    .child(shortcut_button("sc-off", "Rescan folder", "F5", false)),
            )
            .child(narrow),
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
        (
            "1%, shows the minimum fill (widgets::METER_MIN_FILL)",
            0.01,
            p.accent,
        ),
        ("42%", 0.42, p.accent),
        ("78% danger", 0.78, p.danger),
        ("100% success", 1.0, p.success),
    ];
    let mut meter_list = div().w(px(360.0)).flex().flex_col().gap(px(14.0));
    for (label, frac, color) in meters {
        meter_list = meter_list.child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(caption(label))
                .child(meter(frac, color)),
        );
    }
    meter_list = meter_list.child(
        div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(caption("58%, widgets::ruled_meter: a tick every tenth"))
            .child(ui_kit_gpui::widgets::ruled_meter(0.58, p.accent)),
    );
    page(
        "Values and meters",
        "A number and its unit are separate marks; brightness follows magnitude.",
    )
    .child(block(
        "Value with unit",
        Some("widgets::ValueUnit::size: unit in a fixed 24-point slot"),
        sizes,
    ))
    .child(block(
        "Meter",
        Some("widgets::meter: 4 high, raised track"),
        meter_list,
    ))
    .into_any_element()
}

const GLYPHS: [(&str, char); 12] = [
    ("play", glyph::PLAY),
    ("stop", glyph::STOP),
    ("record", glyph::RECORD),
    ("microphone", glyph::MICROPHONE),
    ("headphones", glyph::HEADPHONES),
    ("scissors", glyph::SCISSORS),
    ("crop", glyph::CROP),
    ("trash", glyph::TRASH),
    ("folder open", glyph::FOLDER_OPEN),
    ("floppy disk", glyph::FLOPPY_DISK),
    ("undo", glyph::UNDO),
    ("x", glyph::X),
];

pub fn icons(cx: &App) -> AnyElement {
    let p = palette();
    let painted = vec![
        labelled_item("folder()", icons::folder()).into_any_element(),
        labelled_item("file()", icons::file()).into_any_element(),
        labelled_item("check_badge(danger)", icons::check_badge(p.danger)).into_any_element(),
        labelled_item("check(text_strong)", icons::check(p.text_strong)).into_any_element(),
        labelled_item("chevron(line_strong)", icons::chevron(p.line_strong)).into_any_element(),
        labelled_item(
            "chevron_down(line_strong)",
            icons::chevron_down(p.line_strong),
        )
        .into_any_element(),
        labelled_item(
            "enter_arrow(text_strong)",
            icons::enter_arrow(p.text_strong),
        )
        .into_any_element(),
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
    let mut baseline = div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .h(px(28.0))
        .px(px(10.0))
        .bg(p.raised)
        .rounded(px(5.0));
    for &(_, code) in &GLYPHS[..4] {
        baseline = baseline.child(icons::glyph(code, text::ICON, p.text, cx));
    }
    baseline = baseline.child(div().child("Text beside glyphs"));
    page(
        "Icons",
        "Painted icons for the file list, Phosphor glyphs for everything else.",
    )
    .child(block(
        "Painted",
        Some("icons::folder, file, check_badge, check, chevron, chevron_down, enter_arrow; 16-point box"),
        wrap_row(painted),
    ))
    .child(block("Phosphor glyphs", Some("icons::glyph(code, 17, colour, cx)"), wrap_row(glyphs)))
    .child(block(
        "Glyph alignment",
        Some("glyphs and text are both centred in their box, with no shift; compare them here"),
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
            .hoverable_tooltip(tip(says))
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
        Some("widgets::tip draws widgets::tip_surface; so do the graph hovers. Hover the chips"),
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(wrap_row(vec![
                hover("tip-1", "Rescan", "Scan the whole tree again"),
                hover("tip-2", "Path segment", "Show this folder"),
            ]))
            .child(labelled_item(
                format!("tip_surface, drawn in place: panel, 1 px line edge, inset radius, {TIP_PAD_Y} padding above and below"),
                tip_surface().child("Scan the whole tree again"),
            )),
    ))
    .into_any_element()
}
