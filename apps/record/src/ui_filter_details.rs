use gpui::{ClickEvent, Context, Div, SharedString, Stateful, div, prelude::*, px};
use ui_kit_gpui::glyph;
use ui_kit_gpui::inspect::{Inspect, InspectExt};
use ui_kit_gpui::theme::space;
use ui_kit_gpui::widgets::{Segment, button, segmented};

use crate::app::{App, Undo};
use crate::flow::params::{BAND, BAND_SHAPE, Choice, MAX_BANDS};
use crate::flow::{Band, Kind};
use crate::theme::{self, text};
use crate::ui_bar::icon_with;
use crate::ui_filter_fields::stepped;

pub const ROW_GAP: f32 = 4.0;
const FIELD: f32 = 96.0;
const BAND_FIELDS: [f32; 3] = [88.0, 78.0, 64.0];

#[derive(Clone, Copy)]
pub struct Place {
    pub track: u64,
    pub index: usize,
    pub count: usize,
}

fn row() -> Div {
    div().flex().items_center().gap(px(space::ITEM_X))
}

fn label(content: &'static str) -> Div {
    div().flex_1().min_w_0().truncate().child(content)
}

fn choice<T: 'static>(
    place: Place,
    id: (&'static str, usize),
    choice: &'static Choice<T>,
    active: usize,
    target: impl Fn(&mut Kind) -> Option<&mut T> + 'static,
    cx: &mut Context<App>,
) -> Stateful<Div> {
    let this = cx.weak_entity();
    let options = choice.options.iter().map(|option| Segment::new(*option));
    segmented(id, options, active, move |option, _, cx| {
        this.update(cx, |app, cx| {
            app.edit_kind(place.track, place.index, Undo::OwnStep, |kind| {
                if let Some(target) = target(kind) {
                    choice.set(target, option);
                }
            });
            cx.notify();
        })
        .ok();
    })
    .aria_label(choice.label)
}

fn itself(kind: &mut Kind) -> Option<&mut Kind> {
    Some(kind)
}

fn band_mut(kind: &mut Kind, index: usize) -> Option<&mut Band> {
    match kind {
        Kind::Eq { bands } => bands.get_mut(index),
        _ => None,
    }
}

fn band(app: &App, place: Place, index: usize, bands: &[Band], cx: &mut Context<App>) -> Inspect {
    let Place {
        track,
        index: filter,
        ..
    } = place;
    let shape = choice(
        place,
        (BAND_SHAPE.name, index),
        &BAND_SHAPE,
        BAND_SHAPE.get(&bands[index]),
        move |kind| band_mut(kind, index),
        cx,
    );
    let remove = icon_with(
        ("remove-band", index),
        glyph::X,
        Some(theme::palette().text_dim),
        "Remove this band",
        bands.len() > 1,
        cx,
        move |app, _, _| {
            app.edit_kind(track, filter, Undo::OwnStep, |kind| {
                if let Kind::Eq { bands } = kind
                    && index < bands.len()
                {
                    bands.remove(index);
                }
            });
        },
    );
    let mut fields = div().flex().items_center().gap(px(ROW_GAP));
    for (number, width) in BAND.iter().zip(BAND_FIELDS) {
        let field = app.ui.cards.band(index, number);
        let field = field.and_then(|f| stepped(f, app, track, filter, cx));
        fields = fields.child(div().flex_none().w(px(width)).children(field));
    }
    div()
        .flex()
        .flex_col()
        .gap(px(ROW_GAP))
        .pb(px(ROW_GAP))
        .child(row().child(shape).child(div().flex_1()).child(remove))
        .child(fields)
        .inspect_as(SharedString::from(format!("band {}", index + 1)))
}

fn add_band(place: Place, count: usize, cx: &mut Context<App>) -> Div {
    let enabled = count < MAX_BANDS;
    let add = button("add-band", "Add band", enabled).when(enabled, |b| {
        b.on_click(cx.listener(move |app, _: &ClickEvent, _, cx| {
            app.edit_kind(place.track, place.index, Undo::OwnStep, |kind| {
                if let Kind::Eq { bands } = kind
                    && bands.len() < MAX_BANDS
                {
                    bands.push(Band::fresh());
                }
            });
            cx.notify();
        }))
    });
    div().flex().child(add)
}

fn footer(place: Place, cx: &mut Context<App>) -> Div {
    let Place {
        track,
        index,
        count,
    } = place;
    div()
        .flex()
        .items_center()
        .child(icon_with(
            "filter-up",
            glyph::CARET_UP,
            None,
            "Move this filter up",
            index > 0,
            cx,
            move |app, _, _| app.move_filter(track, index, index - 1),
        ))
        .child(icon_with(
            "filter-down",
            glyph::CARET_DOWN,
            None,
            "Move this filter down",
            index + 1 < count,
            cx,
            move |app, _, _| app.move_filter(track, index, index + 1),
        ))
        .child(div().flex_1())
        .child(icon_with(
            "filter-remove",
            glyph::TRASH,
            None,
            "Remove this filter",
            true,
            cx,
            move |app, _, _| app.remove_filter(track, index),
        ))
}

fn measured(app: &App, track: u64) -> Option<Div> {
    let tracks = match app.measured_together(track) {
        0 => return None,
        1 => "1 other track".to_owned(),
        n => format!("{n} other tracks"),
    };
    Some(theme::label(
        format!("Measured together with {tracks} of this recording"),
        text::SMALL,
        theme::palette().text_dim,
    ))
}

pub fn details(app: &App, place: Place, kind: &Kind, cx: &mut Context<App>) -> Div {
    let Place { track, index, .. } = place;
    let mut body = div()
        .flex()
        .flex_col()
        .gap(px(ROW_GAP))
        .pt(px(ROW_GAP))
        .pr(px(ROW_GAP));
    for number in kind.numbers() {
        let field = app.ui.cards.own(number);
        let field = field.and_then(|f| stepped(f, app, track, index, cx));
        let field = div().flex_none().w(px(FIELD)).children(field);
        body = body.child(row().child(label(number.label)).child(field));
    }
    for (i, option) in kind.choices().iter().enumerate() {
        let active = option.get(kind);
        let options = choice(place, (option.name, i), option, active, itself, cx);
        body = body.child(row().child(label(option.label)).child(options));
    }
    if let Kind::Eq { bands } = kind {
        for i in 0..bands.len() {
            body = body.child(band(app, place, i, bands, cx));
        }
        body = body.child(add_band(place, bands.len(), cx));
    }
    if matches!(kind, Kind::Loudness { .. } | Kind::Leveler { .. }) {
        body = body.children(measured(app, track));
    }
    body.child(footer(place, cx))
}
