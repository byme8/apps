use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    AnyElement, Bounds, Context, DismissEvent, Div, Entity, Pixels, SharedString, Subscription,
    Window, canvas, div, prelude::*, px,
};
use ui_kit_gpui::glyph;
use ui_kit_gpui::menu::{ContextMenu, MenuItem};
use ui_kit_gpui::select::{quiet_glyph_select, quiet_select};
use ui_kit_gpui::theme::{self, palette, radius, space, text};
use ui_kit_gpui::widgets::{Segment, labelled, segmented, tip, toggle_button};

use super::Pane;
use super::offer::{FAST, MODE, Offer, is_current};
use crate::server::event::{ConfigOption, OptionValue, ValueGroup};

const LIGHTNING: char = '\u{E2DE}';
const STANDARD_SPEED: &str = "Standard";
const FAST_SPEED: &str = "Fast";
const CHOICE_MAX_WIDTH: f32 = 180.0;
const GAP: f32 = 8.0;
const CHOICE_GAP: f32 = 4.0;

struct Menu {
    option: String,
    groups: Vec<ValueGroup>,
    list: Entity<ContextMenu>,
    _closed: Subscription,
}

#[derive(Default)]
pub struct Foot {
    anchors: Rc<RefCell<HashMap<String, Bounds<Pixels>>>>,
    menu: Option<Menu>,
}

fn id(option: &ConfigOption) -> SharedString {
    format!("option-{}", option.id).into()
}

impl Foot {
    pub fn is_open(&self) -> bool {
        self.menu.is_some()
    }

    pub fn menu(&self) -> Option<Entity<ContextMenu>> {
        self.menu.as_ref().map(|menu| menu.list.clone())
    }

    pub fn follow(&mut self, offer: &Offer) -> bool {
        let is_stale = self.menu.as_ref().is_some_and(|menu| {
            let mut choices = offer.choices.iter();
            !choices.any(|option| option.id == menu.option && option.groups == menu.groups)
        });
        if is_stale {
            self.menu = None;
        }
        is_stale
    }

    pub fn render(&self, offer: &Offer, cx: &mut Context<Pane>) -> Div {
        let switches: Vec<AnyElement> = offer
            .switches
            .iter()
            .map(|option| switch(option, cx))
            .collect();
        let choices: Vec<AnyElement> = offer
            .choices
            .iter()
            .map(|option| self.choice(option, cx))
            .collect();
        let choices = div()
            .ml_auto()
            .min_w_0()
            .max_w_full()
            .flex()
            .flex_wrap()
            .justify_end()
            .gap(px(CHOICE_GAP))
            .children(choices);
        div()
            .flex_none()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(GAP))
            .px(px(space::INSET_PAD))
            .py(px(space::INSET_PAD_Y))
            .children(switches)
            .when(!offer.choices.is_empty(), |foot| foot.child(choices))
    }

    fn choice(&self, option: &ConfigOption, cx: &mut Context<Pane>) -> AnyElement {
        let p = palette();
        let is_open = self
            .menu
            .as_ref()
            .is_some_and(|menu| menu.option == option.id);
        let label = format!("{}: {}", option.name, option.current_name());
        let about = match &option.description {
            Some(description) => format!("{label}\n{description}"),
            None => label.clone(),
        };
        let current = option.current_name().to_string();
        let select = if option.id == MODE {
            quiet_glyph_select(id(option), glyph::SHIELD, current, true)
        } else {
            quiet_select(id(option), current, None, true)
        };
        let anchors = self.anchors.clone();
        let anchored = option.id.clone();
        let bounds = canvas(
            move |bounds, _, _| {
                anchors.borrow_mut().insert(anchored.clone(), bounds);
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0();
        let opened = option.id.clone();
        labelled(select, label)
            .text_size(px(text::SMALL))
            .font_weight(theme::REGULAR)
            .rounded(px(radius::ROW))
            .aria_expanded(is_open)
            .max_w(px(CHOICE_MAX_WIDTH))
            .child(bounds)
            .when(is_open, |select| {
                select.bg(p.control_active).text_color(p.text_strong)
            })
            .when(!is_open, |select| select.tooltip(tip(about)))
            .on_click(cx.listener(move |pane, _, window, cx| {
                pane.open_choice(&opened, window, cx);
            }))
            .into_any_element()
    }
}

fn switch(option: &ConfigOption, cx: &mut Context<Pane>) -> AnyElement {
    let on = option.value == Some(OptionValue::Switch(true));
    let pane = cx.entity().downgrade();
    let set = option.id.clone();
    let turn = move |on: bool, cx: &mut gpui::App| {
        let _ = pane.update(cx, |pane, cx| {
            pane.set_option(&set, &OptionValue::Switch(on), cx);
        });
    };
    let about = |segment: Segment| match &option.description {
        Some(description) => segment.tooltip(description.clone()),
        None => segment,
    };
    if option.value.is_none() {
        let name = format!("{}: {}", option.name, option.current_name());
        let item = about(Segment::new(name));
        return toggle_button(id(option), item, false, move |on, _, cx| turn(on, cx))
            .into_any_element();
    }
    if option.id == FAST {
        let speeds = [
            Segment::new(STANDARD_SPEED),
            about(Segment::new(FAST_SPEED).glyph(LIGHTNING)),
        ];
        return segmented(id(option), speeds, usize::from(on), move |at, _, cx| {
            turn(at == 1, cx);
        })
        .aria_label(option.name.clone())
        .into_any_element();
    }
    let item = about(Segment::new(option.name.clone()));
    toggle_button(id(option), item, on, move |on, _, cx| turn(on, cx)).into_any_element()
}

fn items(option: &ConfigOption, cx: &mut Context<Pane>) -> Vec<MenuItem> {
    let pane = cx.entity().downgrade();
    let mut items = Vec::new();
    for group in &option.groups {
        if !items.is_empty() {
            items.push(MenuItem::separator());
        }
        if let Some(name) = &group.name {
            items.push(MenuItem::action(name.clone(), false, |_, _| {}));
        }
        for named in &group.values {
            let value = OptionValue::Choice(named.value.clone());
            let (pane, id) = (pane.clone(), option.id.clone());
            let item = MenuItem::action(named.name.clone(), true, move |_, cx| {
                let _ = pane.update(cx, |pane, cx| pane.set_option(&id, &value, cx));
            })
            .checked(is_current(option, named));
            items.push(match &named.description {
                Some(description) => item.tooltip(description.clone()),
                None => item,
            });
        }
    }
    items
}

impl Pane {
    fn open_choice(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let mut options = self.thread.options().list().iter();
        let Some(option) = options.find(|option| option.id == id) else {
            return;
        };
        let Some(picker) = &mut self.options.picker else {
            return;
        };
        let Some(anchor) = picker.foot.anchors.borrow().get(id).copied() else {
            return;
        };
        let items = items(option, cx);
        let list = cx.new(|cx| ContextMenu::anchored_to(anchor, items, window, cx));
        let closed = cx.subscribe(&list, |pane, _, _: &DismissEvent, cx| {
            if let Some(picker) = &mut pane.options.picker {
                picker.foot.menu = None;
            }
            cx.notify();
        });
        picker.foot.menu = Some(Menu {
            option: option.id.clone(),
            groups: option.groups.clone(),
            list,
            _closed: closed,
        });
        cx.notify();
    }
}
