pub mod agents;
mod column;
mod foot;
mod keys;
pub mod offer;
mod row;
mod view;

use std::time::Instant;

use gpui::{App, Context, Entity, FocusHandle, Focusable, Subscription, Window, prelude::*};
use ui_kit_gpui::dialog_focus::DialogFocus;
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};

use super::{Pane, PaneEvent};
use agents::Agents;
use column::Column;
use foot::Foot;

const SEARCH: &str = "Search models";
const SEARCH_PLACEHOLDER: &str = "Search models...";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Models,
    Effort,
}

pub struct ModelPicker {
    search: Entity<TextField>,
    focus: DialogFocus,
    root: FocusHandle,
    models: Column,
    effort: Column,
    foot: Foot,
    opened: Instant,
    order: Vec<String>,
    awaits_effort: bool,
    _typing: Subscription,
}

impl ModelPicker {
    pub fn open(agents: &Agents, window: &mut Window, cx: &mut Context<Pane>) -> Self {
        let search = cx.new(|cx| {
            TextField::new(cx)
                .bare()
                .reading()
                .with_label(SEARCH)
                .with_placeholder(SEARCH_PLACEHOLDER)
        });
        let typing = cx.subscribe_in(&search, window, |pane, _, event, window, cx| match event {
            TextFieldEvent::Changed => pane.search_changed(cx),
            TextFieldEvent::Submit => pane.pick_lit(window, cx),
            TextFieldEvent::Cancel => pane.close_options(window, cx),
        });
        let mut picker = Self {
            search,
            focus: DialogFocus::new(cx),
            root: cx.focus_handle(),
            models: Column::new(cx),
            effort: Column::new(cx),
            foot: Foot::default(),
            opened: Instant::now(),
            order: agents.order(),
            awaits_effort: false,
            _typing: typing,
        };
        let home = picker.home(agents, cx);
        picker.focus.open(Some(&home), window, cx);
        picker
    }

    fn home(&self, agents: &Agents, cx: &App) -> FocusHandle {
        if agents.has_models() {
            self.search.focus_handle(cx)
        } else if agents.own.effort.is_some() {
            self.effort.focus.clone()
        } else {
            self.root.clone()
        }
    }

    fn query(&self, cx: &App) -> String {
        self.search.read(cx).text().trim().to_lowercase()
    }

    fn side(&self, window: &Window, cx: &App) -> Option<Side> {
        let search = self.search.read(cx);
        if self.effort.focus.is_focused(window) {
            Some(Side::Effort)
        } else if search.is_focused(window) || self.models.focus.is_focused(window) {
            Some(Side::Models)
        } else {
            None
        }
    }

    fn follow(&mut self, agents: &Agents, window: &mut Window, cx: &mut App) {
        self.models.settle(&agents.models(&self.order, ""), window);
        self.effort.settle(&agents.efforts(), window);
        let home = self.home(agents, cx);
        let is_home = home.is_focused(window);
        let has_effort = agents.own.effort.is_some();
        let lost_menu = self.foot.follow(&agents.own);
        let lost_effort = !has_effort && self.effort.focus.is_focused(window);
        let target = if self.awaits_effort && has_effort && is_home {
            self.awaits_effort = false;
            Some(self.effort.focus.clone())
        } else if lost_menu || lost_effort {
            Some(home)
        } else {
            None
        };
        if let Some(target) = target {
            window.defer(cx, move |window, cx| window.focus(&target, cx));
        }
    }
}

impl Pane {
    pub(super) fn sync_options(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let message = self.focus_handle(cx);
        let others = &self.options.others;
        let is_offered = !self.thread.options().list().is_empty() || !others.is_empty();
        let agents = Agents::of(&self.thread, self.harness.as_ref(), others);
        let Some(picker) = &mut self.options.picker else {
            return;
        };
        if is_offered && !message.is_focused(window) {
            picker.follow(&agents, window, cx);
            return;
        }
        let holds_focus = picker.root.contains_focused(window, cx) || picker.foot.is_open();
        self.options.picker = None;
        if holds_focus {
            window.defer(cx, move |window, cx| window.focus(&message, cx));
        }
        cx.notify();
    }
}
