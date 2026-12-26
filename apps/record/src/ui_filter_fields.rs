use std::mem::{Discriminant, discriminant};

use gpui::{
    Context, Div, Entity, KeyDownEvent, ScrollHandle, SharedString, Subscription, Window, div,
    prelude::*,
};
use ui_kit_gpui::inspect::{Inspect, InspectExt};
use ui_kit_gpui::number_field::{NumberField, NumberFieldEvent};

use crate::app::{App, Undo};
use crate::flow::params::Number;
use crate::flow::{Band, Filter, Kind};
use crate::project::Track;
use crate::ui_filter_param::{Param, band_count};

const ARROW_STEP: f64 = 10.0;
const FINE_ARROW_STEP: f64 = 1.0;

struct Open {
    track: u64,
    index: usize,
    kind: Option<Discriminant<Kind>>,
}

#[derive(PartialEq)]
struct Shape {
    track: u64,
    index: usize,
    kind: Discriminant<Kind>,
    bands: usize,
}

struct Field {
    param: Param,
    entity: Entity<NumberField>,
    _subscription: Subscription,
}

struct Fields {
    shape: Shape,
    fields: Vec<Field>,
}

#[derive(Default)]
pub struct Cards {
    open: Option<Open>,
    fields: Option<Fields>,
    pub scroll: ScrollHandle,
}

impl Cards {
    pub fn open(&mut self, track: u64, index: usize) {
        self.open = Some(Open {
            track,
            index,
            kind: None,
        });
        self.scroll.scroll_to_item(index);
    }

    pub fn close(&mut self) {
        self.open = None;
        self.fields = None;
    }

    pub fn toggle(&mut self, track: u64, index: usize) {
        if self.is_open(track, index) {
            self.close();
        } else {
            self.open(track, index);
        }
    }

    pub fn is_open(&self, track: u64, index: usize) -> bool {
        let is_this = |open: &Open| open.track == track && open.index == index;
        self.open.as_ref().is_some_and(is_this)
    }

    pub fn follow(&mut self, track: u64, from: usize, to: usize) {
        if self.is_open(track, from) {
            self.open(track, to);
        }
    }

    fn settle(&mut self, track: u64, filters: &[Filter]) -> Option<usize> {
        let open = self.open.as_mut().filter(|open| open.track == track)?;
        let kind = |i: usize| filters.get(i).map(|f| discriminant(&f.kind));
        open.kind = open.kind.or_else(|| kind(open.index));
        let wanted = open.kind?;
        open.index = (0..filters.len())
            .filter(|i| kind(*i) == Some(wanted))
            .min_by_key(|i| i.abs_diff(open.index))?;
        Some(open.index)
    }

    pub fn own(&self, number: &Number<Kind>) -> Option<&Entity<NumberField>> {
        self.find(|param| matches!(param, Param::Own(n) if n.name == number.name))
    }

    pub fn band(&self, index: usize, number: &Number<Band>) -> Option<&Entity<NumberField>> {
        self.find(|param| matches!(param, Param::Band(i, n) if i == index && n.name == number.name))
    }

    fn find(&self, is_wanted: impl Fn(Param) -> bool) -> Option<&Entity<NumberField>> {
        let fields = &self.fields.as_ref()?.fields;
        fields
            .iter()
            .find(|field| is_wanted(field.param))
            .map(|field| &field.entity)
    }
}

fn build(
    track: u64,
    index: usize,
    kind: &Kind,
    param: Param,
    window: &mut Window,
    cx: &mut Context<App>,
) -> Field {
    let (low, high) = param.range();
    let value = param.get(kind).unwrap_or(low);
    let entity = cx.new(|cx| {
        let (format, parse) = (param.unit().format(), param.unit().parse());
        NumberField::new(value, low..=high, param.speed(), format, parse, window, cx)
            .with_label(param.label())
    });
    let subscription = cx.subscribe(&entity, move |app, _, event: &NumberFieldEvent, cx| {
        match *event {
            NumberFieldEvent::Changed(value) => {
                app.edit_kind(track, index, Undo::WholeDrag, |kind| param.set(kind, value));
            }
            NumberFieldEvent::EditStarted | NumberFieldEvent::EditEnded => app.end_edit(),
        }
        cx.notify();
    });
    Field {
        param,
        entity,
        _subscription: subscription,
    }
}

pub fn sync(app: &mut App, track: &Track, window: &mut Window, cx: &mut Context<App>) {
    let filters = app.filters_of(track).to_vec();
    let Some(index) = app.ui.cards.settle(track.id, &filters) else {
        app.ui.cards.close();
        return;
    };
    let kind = &filters[index].kind;
    let shape = Shape {
        track: track.id,
        index,
        kind: discriminant(kind),
        bands: band_count(kind),
    };
    let current = app.ui.cards.fields.as_ref();
    let Some(current) = current.filter(|fields| fields.shape == shape) else {
        let fields = Param::all(kind)
            .into_iter()
            .map(|param| build(track.id, index, kind, param, window, cx))
            .collect();
        app.ui.cards.fields = Some(Fields { shape, fields });
        return;
    };
    for field in &current.fields {
        let Some(value) = field.param.get(kind) else {
            continue;
        };
        field.entity.update(cx, |field, cx| {
            if !field.is_editing() {
                field.set_value(value, cx);
            }
        });
    }
}

fn arrow(event: &KeyDownEvent) -> Option<f64> {
    let modifiers = event.keystroke.modifiers;
    if modifiers.control || modifiers.alt || modifiers.platform || modifiers.function {
        return None;
    }
    let step = if modifiers.shift {
        FINE_ARROW_STEP
    } else {
        ARROW_STEP
    };
    match event.keystroke.key.as_str() {
        "up" => Some(step),
        "down" => Some(-step),
        _ => None,
    }
}

pub fn stepped(
    entity: &Entity<NumberField>,
    app: &App,
    track: u64,
    index: usize,
    cx: &mut Context<App>,
) -> Option<Inspect> {
    let fields = &app.ui.cards.fields.as_ref()?.fields;
    let param = fields.iter().find(|f| f.entity == *entity)?.param;
    let field = entity.clone();
    let name = SharedString::from(format!("field \"{}\"", param.label()));
    let keys = cx.listener(move |app: &mut App, event: &KeyDownEvent, _, cx| {
        let Some(steps) = arrow(event).filter(|_| !field.read(cx).is_editing()) else {
            return;
        };
        let undo = if event.is_held {
            Undo::WithPrevious
        } else {
            Undo::OwnStep
        };
        app.edit_kind(track, index, undo, |kind| {
            if let Some(value) = param.get(kind) {
                param.set(kind, value + steps * param.speed());
            }
        });
        cx.stop_propagation();
        cx.notify();
    });
    let wrapper: Div = div().w_full().on_key_down(keys).child(entity.clone());
    Some(wrapper.inspect_as(name))
}
