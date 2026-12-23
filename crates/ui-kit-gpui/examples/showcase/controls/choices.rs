use gpui::{AnyElement, SharedString, div, prelude::*, px};
use ui_kit_gpui::chip::filter_chip;
use ui_kit_gpui::glyph;
use ui_kit_gpui::select::{quiet_select, select_button};
use ui_kit_gpui::widgets::{
    Round, Segment, button, icon_button, labelled, pill_button, round_button, segmented, tip,
};

use crate::page::{block, labelled_item, wrap_row};

const GLYPHS: [(&str, char); 27] = [
    ("arrow up", glyph::ARROW_UP),
    ("plus", glyph::PLUS),
    ("folder", glyph::FOLDER),
    ("check circle", glyph::CHECK_CIRCLE),
    ("warning circle", glyph::WARNING_CIRCLE),
    ("question", glyph::QUESTION),
    ("microphone", glyph::MICROPHONE),
    ("caret up", glyph::CARET_UP),
    ("caret down", glyph::CARET_DOWN),
    ("play", glyph::PLAY),
    ("stop", glyph::STOP),
    ("record", glyph::RECORD),
    ("speaker muted", glyph::SPEAKER_MUTED),
    ("speaker high", glyph::SPEAKER_HIGH),
    ("headphones", glyph::HEADPHONES),
    ("scissors", glyph::SCISSORS),
    ("crop", glyph::CROP),
    ("x", glyph::X),
    ("split horizontal", glyph::SPLIT_HORIZONTAL),
    ("magnet", glyph::MAGNET),
    ("arrows out", glyph::ARROWS_OUT_HORIZONTAL),
    ("zoom in", glyph::ZOOM_IN),
    ("zoom out", glyph::ZOOM_OUT),
    ("trash", glyph::TRASH),
    ("shield", glyph::SHIELD),
    ("chart line", glyph::CHART_LINE),
    ("list", glyph::LIST),
];

pub fn glyphs() -> AnyElement {
    let items = GLYPHS
        .iter()
        .enumerate()
        .map(|(i, &(name, g))| {
            labelled_item(
                name,
                labelled(
                    icon_button(("ib-all", i), g, None, true).hoverable_tooltip(tip(name)),
                    name,
                ),
            )
            .w(px(96.0))
            .into_any_element()
        })
        .collect();
    wrap_row(items).into_any_element()
}

fn row(enabled: bool) -> AnyElement {
    let id = |name: &str| SharedString::from(format!("choice-{name}-{enabled}"));
    let detail = || Some(SharedString::from("Default"));
    wrap_row(vec![
        labelled_item(
            "round, send",
            round_button(id("send"), Round::Send, "Send", enabled),
        )
        .into_any_element(),
        labelled_item(
            "round, stop",
            round_button(id("stop"), Round::Stop, "Stop", enabled),
        )
        .into_any_element(),
        labelled_item("pill", pill_button(id("pill"), "Queue", enabled)).into_any_element(),
        labelled_item("outlined", button(id("button"), "Cancel", enabled)).into_any_element(),
        labelled_item(
            "select",
            select_button(id("select"), "Opus", detail(), enabled),
        )
        .into_any_element(),
        labelled_item(
            "quiet select",
            quiet_select(id("quiet"), "Opus", detail(), enabled),
        )
        .into_any_element(),
        labelled_item(
            "segmented",
            segmented(
                id("segmented"),
                ["Day", "Week", "Month"].map(|name| Segment::new(name).enabled(enabled)),
                1,
                |_, _, _| {},
            ),
        )
        .into_any_element(),
    ])
    .into_any_element()
}

pub fn choices() -> AnyElement {
    block(
        "Round, pill, select, segmented, chip",
        Some("the second row is disabled"),
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(20.0))
            .child(row(true))
            .child(row(false))
            .child(labelled_item(
                "chip",
                filter_chip(
                    "choice-chip",
                    "src/list.rs",
                    "Remove the filter src/list.rs",
                ),
            )),
    )
    .into_any_element()
}
