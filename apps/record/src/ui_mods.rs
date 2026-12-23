use gpui::{Context, Div, Window, div, prelude::*, px};
use ui_kit_gpui::glyph;
use ui_kit_gpui::icons;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::theme::{radius, space};
use ui_kit_gpui::widgets::tip;

use crate::app::{Action, App, Target};
use crate::project::Modification;
use crate::theme::{self, clock, text};
use crate::ui_bar::icon;
use crate::ui_mod_fields::sync;

const FIELD: f32 = 76.0;
const CARD_PAD_X: f32 = 10.0;
const CARD_PAD_Y: f32 = 6.0;

pub fn panel(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> Div {
    let Some(track) = app.track().cloned() else {
        app.ui.fields = None;
        return div()
            .flex()
            .flex_col()
            .child(theme::strong(
                "Modifications",
                text::SECTION,
                theme::palette().text_strong,
            ))
            .child(theme::dim(
                "Select a track to see the modifications applied to it.",
            ));
    };
    sync(app, &track, window, cx);
    let Some(fields) = &app.ui.fields else {
        return div();
    };
    let rate = track.rate.max(1) as f64;
    let length = track.frames as f64 / rate;
    let mut about = format!("{} of {}", clock(track.seconds()), clock(length));
    if !track.notes.is_empty() {
        about = format!("{about}  ·  {}", track.notes);
    }
    let path = app.project.resolve(&track.source).display().to_string();
    let starts = div()
        .mt(px(12.0))
        .flex()
        .items_center()
        .gap(px(space::ITEM_X))
        .child("Starts at")
        .child(div().w(px(FIELD)).child(fields.offset.clone()))
        .child(div().flex_1())
        .child(icon(
            "export-track",
            glyph::EXPORT,
            None,
            "Export this track",
            true,
            cx,
            Action::Export(Target::Track(track.id)),
        ));
    let heading = div()
        .mt(px(11.0))
        .flex()
        .items_center()
        .gap(px(space::ITEM_X))
        .child(theme::strong(
            "Modifications",
            text::SECTION,
            theme::palette().text_strong,
        ))
        .child(theme::label(
            track.mods.len().to_string(),
            text::SMALL,
            theme::palette().text_dim,
        ));
    let column = div()
        .flex()
        .flex_col()
        .size_full()
        .min_h_0()
        .child(
            theme::strong(
                track.name.clone(),
                text::HEADING,
                theme::palette().text_strong,
            )
            .truncate(),
        )
        .child(theme::dim(about))
        .child(
            div()
                .id("source-path")
                .text_size(px(text::SMALL))
                .text_color(theme::palette().text_dim)
                .truncate()
                .hoverable_tooltip(tip(path.clone()))
                .child(path),
        )
        .child(starts.inspect_as("starts at"))
        .child(
            div()
                .flex_none()
                .mt(px(15.0))
                .h(px(1.0))
                .bg(theme::palette().line),
        )
        .child(heading);
    if track.mods.is_empty() {
        let hint = "None. Drag across the track to select a range, then press Del to cut it or Ctrl+T to keep only it. The source file is never changed.";
        return column.child(theme::dim(hint));
    }
    let mut list = div()
        .id("modifications")
        .flex()
        .flex_col()
        .gap(px(4.0))
        .flex_1()
        .min_h_0()
        .overflow_y_scroll();
    for (i, (m, (from, to))) in track.mods.iter().zip(&fields.ranges).enumerate() {
        let (sym, label) = match m {
            Modification::Cut { .. } => (glyph::SCISSORS, "Cut"),
            Modification::Trim { .. } => (glyph::CROP, "Keep only"),
        };
        let top = div()
            .flex()
            .items_center()
            .gap(px(space::ITEM_X))
            .child(icons::glyph(sym, text::ICON, theme::palette().accent, cx))
            .child(label)
            .child(div().flex_1())
            .child(icon(
                ("remove-mod", i),
                glyph::X,
                Some(theme::palette().text_dim),
                "Remove this modification",
                true,
                cx,
                Action::RemoveMod(track.id, i),
            ));
        let range = div()
            .flex()
            .items_center()
            .gap(px(space::ITEM_X))
            .child(div().w(px(FIELD)).child(from.clone()))
            .child(theme::dim("to"))
            .child(div().w(px(FIELD)).child(to.clone()));
        list = list.child(
            div()
                .flex()
                .flex_none()
                .flex_col()
                .gap(px(2.0))
                .bg(theme::palette().popover)
                .border_1()
                .border_color(theme::palette().line)
                .rounded(px(radius::CARD))
                .pl(px(CARD_PAD_X))
                .py(px(CARD_PAD_Y))
                .child(top)
                .child(range)
                .inspect_as("modification"),
        );
    }
    column
        .child(theme::label(
            "Times are positions in the source file.",
            text::SMALL,
            theme::palette().text_dim,
        ))
        .child(list.mt(px(6.0)))
}
