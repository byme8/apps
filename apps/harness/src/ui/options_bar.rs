use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, Bounds, Context, DismissEvent, Entity, Pixels, SharedString, Subscription, Window,
    canvas, div, prelude::*, px,
};
use ui_kit_gpui::dialog::checkbox_enabled;
use ui_kit_gpui::menu::{ContextMenu, MenuItem};
use ui_kit_gpui::select::select_button;
use ui_kit_gpui::theme::space;
use ui_kit_gpui::widgets::{labelled, tip};

use super::shell::Shell;
use crate::server::event::{ConfigOption, OptionValue};

const SELECT_MAX_WIDTH: f32 = 260.0;

type Anchor = Rc<Cell<Option<Bounds<Pixels>>>>;

#[derive(Default)]
pub struct OptionsBar {
    anchors: Vec<Anchor>,
    menu: Option<(Entity<ContextMenu>, Subscription)>,
}

impl OptionsBar {
    pub fn menu(&self) -> Option<Entity<ContextMenu>> {
        self.menu.as_ref().map(|(menu, _)| menu.clone())
    }

    pub fn render(
        &mut self,
        options: &[ConfigOption],
        enabled: bool,
        cx: &mut Context<Shell>,
    ) -> Option<AnyElement> {
        if options.is_empty() {
            return None;
        }
        self.anchors.resize_with(options.len(), Anchor::default);
        let controls: Vec<AnyElement> = options
            .iter()
            .enumerate()
            .map(|(at, option)| match option.value {
                OptionValue::Choice(_) => self.select(at, option, enabled, cx),
                OptionValue::Switch(on) => switch(at, option, on, enabled, cx),
            })
            .collect();
        Some(
            div()
                .w_full()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(space::ITEM_X))
                .children(controls)
                .into_any_element(),
        )
    }

    fn select(
        &self,
        at: usize,
        option: &ConfigOption,
        enabled: bool,
        cx: &mut Context<Shell>,
    ) -> AnyElement {
        let current = option.current_name().to_string();
        let label = format!("{}: {current}", option.name);
        let anchor = self.anchors[at].clone();
        let bounds = canvas(
            move |bounds, _, _| anchor.set(Some(bounds)),
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();
        let detail = SharedString::from(option.name.clone());
        let select = select_button(("option", at), current, Some(detail), enabled)
            .max_w(px(SELECT_MAX_WIDTH))
            .child(bounds)
            .when(self.menu.is_none(), |select| {
                select.tooltip(tip(described(option)))
            })
            .when(enabled, |select| {
                select.on_click(
                    cx.listener(move |shell, _, window, cx| shell.open_options(at, window, cx)),
                )
            });
        labelled(select, label).into_any_element()
    }

    pub fn open(
        &mut self,
        at: usize,
        option: &ConfigOption,
        window: &mut Window,
        cx: &mut Context<Shell>,
    ) {
        let Some(anchor) = self.anchors.get(at).and_then(|anchor| anchor.get()) else {
            return;
        };
        let items = items(option, cx);
        let menu = cx.new(|cx| ContextMenu::anchored_to(anchor, items, window, cx));
        let closed = cx.subscribe(&menu, |shell, _, _: &DismissEvent, cx| {
            shell.options.menu = None;
            cx.notify();
        });
        self.menu = Some((menu, closed));
    }
}

fn items(option: &ConfigOption, cx: &mut Context<Shell>) -> Vec<MenuItem> {
    let shell = cx.entity().downgrade();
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
            let on = option.value == value;
            let (shell, id) = (shell.clone(), option.id.clone());
            let item = MenuItem::action(named.name.clone(), true, move |_, cx| {
                let _ = shell.update(cx, |shell, cx| shell.set_option(&id, &value, cx));
            })
            .checked(on);
            items.push(match &named.description {
                Some(description) => item.tooltip(description.clone()),
                None => item,
            });
        }
    }
    items
}

fn switch(
    at: usize,
    option: &ConfigOption,
    on: bool,
    enabled: bool,
    cx: &mut Context<Shell>,
) -> AnyElement {
    let id = option.id.clone();
    let id_shown = format!("option-switch-{at}");
    checkbox_enabled(id_shown, option.name.clone(), on, enabled)
        .ml_0()
        .tooltip(tip(described(option)))
        .when(enabled, |switch| {
            switch.on_click(cx.listener(move |shell, _, _, cx| {
                shell.set_option(&id, &OptionValue::Switch(!on), cx);
            }))
        })
        .into_any_element()
}

fn described(option: &ConfigOption) -> String {
    match &option.description {
        Some(description) => format!("{}: {description}", option.name),
        None => option.name.clone(),
    }
}
