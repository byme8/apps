use gpui::{Context, Entity, Window, prelude::*};
use ui_kit_gpui::number_field::{NumberField, NumberFieldEvent};

use crate::app::App;
use crate::edit::Span;
use crate::project::Track;
use crate::theme::{clock, parse_clock};
use crate::view::ModFields;

const MAX_OFFSET: f64 = 86_400.0;
const SPEED: f64 = 0.01;

fn field(
    value: f64,
    max: f64,
    label: &str,
    window: &mut Window,
    cx: &mut Context<App>,
) -> Entity<NumberField> {
    let label = label.to_owned();
    cx.new(|cx| {
        NumberField::new(value, 0.0..=max, SPEED, clock, parse_clock, window, cx).with_label(label)
    })
}

fn set_range(app: &mut App, id: u64, index: usize, cx: &mut Context<App>) {
    let Some(fields) = &app.ui.fields else { return };
    let Some((from, to)) = fields.ranges.get(index) else {
        return;
    };
    let (a, b) = (from.read(cx).value(), to.read(cx).value());
    let Some(t) = app.project.track_mut(id) else {
        return;
    };
    let rate = t.rate.max(1) as f64;
    if let Some(m) = t.mods.get_mut(index) {
        m.set_range(Span {
            start: (a.min(b) * rate) as u64,
            end: (a.max(b) * rate) as u64,
        });
    }
}

fn build(track: &Track, window: &mut Window, cx: &mut Context<App>) -> ModFields {
    let id = track.id;
    let rate = track.rate.max(1) as f64;
    let length = track.frames as f64 / rate;
    let offset = field(track.offset, MAX_OFFSET, "Starts at", window, cx);
    let mut subscriptions = vec![
        cx.subscribe(&offset, move |app, _, e: &NumberFieldEvent, cx| {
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
        }),
    ];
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
    ModFields {
        track: id,
        count: track.mods.len(),
        offset,
        ranges,
        _subscriptions: subscriptions,
    }
}

pub fn sync(app: &mut App, track: &Track, window: &mut Window, cx: &mut Context<App>) {
    let fresh = app
        .ui
        .fields
        .as_ref()
        .is_none_or(|f| f.track != track.id || f.count != track.mods.len());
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
