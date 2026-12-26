use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    AnyElement, Bounds, Context, DismissEvent, Div, Entity, Pixels, SharedString, Subscription,
    Window, canvas, div, prelude::*, px,
};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::menu::{ContextMenu, MenuItem};
use ui_kit_gpui::select::select_button;
use ui_kit_gpui::settings_page::{card, dim, row, section, setting_row, small_dim};
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::labelled;

use super::SettingsWindow;
use crate::harness::{Harness, Mode};

const TITLE: &str = "Permission mode";
const OWN_SETTINGS: &str = "The mode of its own settings";
const LIMITED: &str = "Not on every model";
const NEVER_ASKS: &str = "Never asks.";
const NO_AGENTS: &str = "Shown once the agent server runs.";
const NONE_READY: &str = "Shown once an agent is ready.";
const SELECT_MAX_WIDTH: f32 = 200.0;

#[derive(Default)]
pub struct ModeMenu {
    anchors: Rc<RefCell<HashMap<String, Bounds<Pixels>>>>,
    open: Option<OpenMenu>,
}

struct OpenMenu {
    harness: String,
    list: Entity<ContextMenu>,
    _closed: Subscription,
}

impl ModeMenu {
    pub fn overlays(&self) -> Vec<AnyElement> {
        let list = self.open.as_ref().map(|open| open.list.clone());
        list.into_iter()
            .map(IntoElement::into_any_element)
            .collect()
    }

    fn is_open_for(&self, harness: &str) -> bool {
        self.open.as_ref().is_some_and(|o| o.harness == harness)
    }
}

struct About {
    mode: String,
    start: String,
    never_asks: bool,
}

fn set_by(harness: &Harness) -> String {
    format!("Set by {}", harness.name)
}

fn asking(harness: &Harness) -> &str {
    let mode = harness.mode(&harness.asking_mode);
    mode.map_or(&harness.asking_mode, |mode| &mode.name)
}

fn what_it_does(mode: &Mode, asking: &str) -> String {
    let does = if mode.never_asks {
        Some(NEVER_ASKS.to_string())
    } else {
        let description = mode.description.as_ref();
        description.map(|description| format!("{description}."))
    };
    let limit = format!("Where it is not offered, a new thread starts in {asking}.");
    let limit = mode.is_limited.then_some(limit);
    let sentences: Vec<String> = does.into_iter().chain(limit).collect();
    sentences.join(" ")
}

fn by_agent(ending: &str) -> String {
    format!(
        "When an agent starts a thread on a model without its own mode, the thread starts in {ending}."
    )
}

fn about(harness: &Harness, chosen: Option<&str>) -> About {
    let asking = asking(harness);
    let name = &harness.name;
    match chosen.map(|chosen| harness.mode(chosen)) {
        None => About {
            mode: format!("New threads start in the mode that {name} itself is set to."),
            start: by_agent(asking),
            never_asks: false,
        },
        Some(None) => About {
            mode: format!(
                "{name} does not offer this mode any more. New threads start in {asking}."
            ),
            start: by_agent(asking),
            never_asks: false,
        },
        Some(Some(mode)) => About {
            mode: what_it_does(mode, asking),
            start: by_agent(if mode.never_asks {
                "this one and never asks"
            } else {
                "this one"
            }),
            never_asks: mode.never_asks,
        },
    }
}

fn paragraphs(about: About) -> Div {
    let start = small_dim(about.start).w_full();
    let start = if about.never_asks {
        start.text_color(palette().text)
    } else {
        start
    };
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(space::ITEM_Y))
        .child(small_dim(about.mode).w_full())
        .child(start)
}

fn tooltip(mode: &Mode) -> Option<String> {
    let limited = mode.is_limited.then(|| LIMITED.to_string());
    let description = mode.description.clone().into_iter();
    let lines: Vec<String> = description.chain(limited).collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

impl SettingsWindow {
    pub(super) fn new_threads(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let harnesses = self.seen.harnesses.iter();
        let mut ready = harnesses.filter(|h| h.is_ready()).peekable();
        let is_known = self.seen.knows_harnesses();
        let shown = if is_known && ready.peek().is_some() {
            let rows = ready.enumerate();
            card().children(rows.map(|(at, harness)| self.mode_row(at == 0, harness, cx)))
        } else {
            let why = if is_known { NONE_READY } else { NO_AGENTS };
            card().child(row(true).child(dim(why)))
        };
        section("New threads", None)
            .child(shown)
            .inspect_as("new threads")
    }

    fn mode_row(&self, first: bool, harness: &Harness, cx: &mut Context<Self>) -> Div {
        let chosen = self.seen.default_modes.get(&harness.id);
        let chosen = chosen.map(String::as_str);
        let value = match chosen {
            Some(chosen) => {
                let mode = harness.mode(chosen);
                mode.map_or(chosen, |mode| &mode.name).to_string()
            }
            None => set_by(harness),
        };
        setting_row(
            first,
            TITLE,
            Some(harness.name.clone().into()),
            paragraphs(about(harness, chosen)),
            self.mode_select(harness, value, cx),
        )
    }

    fn mode_select(
        &self,
        harness: &Harness,
        value: String,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let p = palette();
        let is_open = self.modes.is_open_for(&harness.id);
        let anchors = self.modes.anchors.clone();
        let (anchored, opened) = (harness.id.clone(), harness.id.clone());
        let bounds = canvas(
            move |bounds, _, _| {
                anchors.borrow_mut().insert(anchored.clone(), bounds);
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0();
        let label = format!("{TITLE} for {}: {value}", harness.name);
        let id = SharedString::from(format!("default-mode-{}", harness.id));
        labelled(select_button(id, value, None, true), label)
            .aria_expanded(is_open)
            .max_w(px(SELECT_MAX_WIDTH))
            .child(bounds)
            .when(is_open, |select| {
                select.bg(p.control_active).text_color(p.text_strong)
            })
            .on_click(cx.listener(move |settings, _, window, cx| {
                settings.open_modes(&opened, window, cx);
            }))
    }

    fn mode_items(&self, harness: &Harness) -> Vec<MenuItem> {
        let chosen = self.seen.default_modes.get(&harness.id);
        let shell = self.shell.downgrade();
        let item = |name: String, mode: Option<String>| {
            let (shell, id) = (shell.clone(), harness.id.clone());
            let is_chosen = chosen == mode.as_ref();
            MenuItem::action(name, true, move |_, cx| {
                let mode = mode.clone();
                let _ = shell.update(cx, |shell, cx| shell.set_default_mode(&id, mode, cx));
            })
            .checked(is_chosen)
        };
        let own = item(set_by(harness), None).tooltip(OWN_SETTINGS);
        let modes = harness.modes.iter().map(|mode| {
            let item = item(mode.name.clone(), Some(mode.value.clone()));
            match tooltip(mode) {
                Some(about) => item.tooltip(about),
                None => item,
            }
        });
        [own, MenuItem::separator()]
            .into_iter()
            .chain(modes)
            .collect()
    }

    fn open_modes(&mut self, harness: &str, window: &mut Window, cx: &mut Context<Self>) {
        let anchor = self.modes.anchors.borrow().get(harness).copied();
        let mut harnesses = self.seen.harnesses.iter();
        let (Some(anchor), Some(harness)) = (anchor, harnesses.find(|h| h.id == harness)) else {
            return;
        };
        let items = self.mode_items(harness);
        let harness = harness.id.clone();
        let list = cx.new(|cx| ContextMenu::anchored_to(anchor, items, window, cx));
        let closed = cx.subscribe(&list, |settings, _, _: &DismissEvent, cx| {
            settings.modes.open = None;
            cx.notify();
        });
        self.modes.open = Some(OpenMenu {
            harness,
            list,
            _closed: closed,
        });
        cx.notify();
    }
}
