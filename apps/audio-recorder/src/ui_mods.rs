use gpui::{Context, Div, Entity, Window, div, prelude::*, px};
use ui_kit_gpui::glyph;
use ui_kit_gpui::icons;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::number_field::{NumberField, NumberFieldEvent};
use ui_kit_gpui::theme::{radius, space};
use ui_kit_gpui::widgets::tip;

use crate::app::{Action, App, Target};
use crate::edit::Span;
use crate::project::{Modification, Track};
use crate::theme::{self, clock, parse_clock, text};
use crate::ui_bar::icon;
use crate::view::ModFields;

const MAX_OFFSET: f64 = 86_400.0;
const SPEED: f64 = 0.01;
const FIELD: f32 = 76.0;
const CARD_PAD_X: f32 = 10.0;
const CARD_PAD_Y: f32 = 6.0;

fn field(value: f64, max: f64, label: &str, window: &mut Window, cx: &mut Context<App>) -> Entity<NumberField> {
    let label = label.to_owned();
    cx.new(|cx| NumberField::new(value, 0.0..=max, SPEED, clock, parse_clock, window, cx).with_label(label))
}

fn set_range(app: &mut App, id: u64, index: usize, cx: &mut Context<App>) {
    let Some(fields) = &app.ui.fields else { return };
    let Some((from, to)) = fields.ranges.get(index) else { return };
    let (a, b) = (from.read(cx).value(), to.read(cx).value());
    let Some(t) = app.project.track_mut(id) else { return };
    let rate = t.rate.max(1) as f64;
    if let Some(m) = t.mods.get_mut(index) {
        m.set_range(Span { start: (a.min(b) * rate) as u64, end: (a.max(b) * rate) as u64 });
    }
}

fn build(track: &Track, window: &mut Window, cx: &mut Context<App>) -> ModFields {
    let id = track.id;
    let rate = track.rate.max(1) as f64;
    let length = track.frames as f64 / rate;
    let offset = field(track.offset, MAX_OFFSET, "Starts at", window, cx);
    let mut subscriptions = vec![cx.subscribe(&offset, move |app, _, e: &NumberFieldEvent, cx| {
        match *e {
            NumberFieldEvent::Changed(v) => {
                app.begin_edit();
                if let Some(t) = app.project.track_mut(id) {
                    t.offset = v;
                }
            }
            NumberFieldEvent::EditEnded => app.end_edit(),
            NumberFieldEvent::EditStarted => {}
        }
        cx.notify();
    })];
    let mut ranges = Vec::new();
    for (i, m) in track.mods.iter().enumerate() {
        let range = m.range();
        let from = field(range.start as f64 / rate, length, "From", window, cx);
        let to = field(range.end as f64 / rate, length, "To", window, cx);
        for f in [&from, &to] {
            subscriptions.push(cx.subscribe(f, move |app, _, e: &NumberFieldEvent, cx| {
                match e {
                    NumberFieldEvent::Changed(_) => {
                        app.begin_edit();
                        set_range(app, id, i, cx);
                    }
                    NumberFieldEvent::EditEnded => app.end_edit(),
                    NumberFieldEvent::EditStarted => {}
                }
                cx.notify();
            }));
        }
        ranges.push((from, to));
    }
    ModFields { track: id, count: track.mods.len(), offset, ranges, _subscriptions: subscriptions }
}

fn sync(app: &mut App, track: &Track, window: &mut Window, cx: &mut Context<App>) {
    let fresh = app.ui.fields.as_ref().is_none_or(|f| f.track != track.id || f.count != track.mods.len());
    if fresh {
        app.ui.fields = Some(build(track, window, cx));
        return;
    }
    let Some(fields) = &app.ui.fields else { return };
    let rate = track.rate.max(1) as f64;
    let mut values = vec![(fields.offset.clone(), track.offset)];
    for (m, (from, to)) in track.mods.iter().zip(&fields.ranges) {
        let range = m.range();
        values.push((from.clone(), range.start as f64 / rate));
        values.push((to.clone(), range.end as f64 / rate));
    }
    for (f, v) in values {
        f.update(cx, |f, cx| {
            if !f.is_editing() {
                f.set_value(v, cx);
            }
        });
    }
}

pub fn panel(app: &mut App, window: &mut Window, cx: &mut Context<App>) -> Div {
    let Some(track) = app.track().cloned() else {
        app.ui.fields = None;
        return div()
            .flex()
            .flex_col()
            .child(theme::strong("Modifications", text::SECTION, theme::palette().text_strong))
            .child(theme::dim("Select a track to see the modifications applied to it."));
    };
    sync(app, &track, window, cx);
    let Some(fields) = &app.ui.fields else { return div() };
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
        .child(icon("export-track", glyph::EXPORT, None, "Export this track", true, cx, Action::Export(Target::Track(track.id))));
    let heading = div()
        .mt(px(11.0))
        .flex()
        .items_center()
        .gap(px(space::ITEM_X))
        .child(theme::strong("Modifications", text::SECTION, theme::palette().text_strong))
        .child(theme::label(track.mods.len().to_string(), text::SMALL, theme::palette().text_dim));
    let column = div()
        .flex()
        .flex_col()
        .size_full()
        .min_h_0()
        .child(theme::strong(track.name.clone(), text::HEADING, theme::palette().text_strong).truncate())
        .child(theme::dim(about))
        .child(
            div()
                .id("source-path")
                .text_size(px(text::SMALL))
                .text_color(theme::palette().text_dim)
                .truncate()
                .tooltip(tip(path.clone()))
                .child(path),
        )
        .child(starts.inspect_as("starts at"))
        .child(div().flex_none().mt(px(15.0)).h(px(1.0)).bg(theme::palette().line))
        .child(heading);
    if track.mods.is_empty() {
        let hint = "None. Drag across the track to select a range, then press Del to cut it or Ctrl+T to keep only it. The source file is never changed.";
        return column.child(theme::dim(hint));
    }
    let mut list = div().id("modifications").flex().flex_col().gap(px(4.0)).flex_1().min_h_0().overflow_y_scroll();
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
            .child(icon(("remove-mod", i), glyph::X, Some(theme::palette().text_dim), "Remove this modification", true, cx, Action::RemoveMod(track.id, i)));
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
                .bg(theme::palette().raised)
                .rounded(px(radius::BUTTON))
                .pl(px(CARD_PAD_X))
                .py(px(CARD_PAD_Y))
                .child(top)
                .child(range)
                .inspect_as("modification"),
        );
    }
    column
        .child(theme::label("Times are positions in the source file.", text::SMALL, theme::palette().text_dim))
        .child(list.mt(px(6.0)))
}
