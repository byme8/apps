use gpui::{AnyElement, Context, Entity, FocusHandle, Subscription, Window, div, prelude::*, px};
use ui_kit_gpui::chrome::TITLE_HEIGHT;
use ui_kit_gpui::filter_list::{FilterItem, FilterList, FilterListEvent};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::theme::{palette, space};

use super::ops_ui::OpAction;
use super::shell::Shell;

pub struct Picker {
    pub list: Entity<FilterList>,
    pub choices: Vec<Choice>,
    pub opener: Option<FocusHandle>,
    _events: Subscription,
}

#[derive(Clone)]
pub struct Choice {
    pub name: String,
    pub remote: bool,
    pub current: bool,
}

impl Choice {
    fn action(&self) -> OpAction {
        if self.remote {
            OpAction::CheckoutRemote(self.name.clone())
        } else {
            OpAction::Checkout(self.name.clone())
        }
    }

    fn item(&self) -> FilterItem {
        let item = FilterItem::new(self.name.clone()).disabled(self.current);
        if self.current {
            item.trailing("current").color(palette().accent)
        } else if self.remote {
            item.trailing("remote")
        } else {
            item
        }
    }
}

impl Shell {
    pub fn open_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(open) = self.chrome.picker.take() {
            self.return_focus(open.opener, window, cx);
            cx.notify();
            return;
        }
        let opener = window.focused(cx);
        let choices = self.all_choices();
        let items = choices.iter().map(Choice::item).collect();
        let list = cx.new(|cx| {
            FilterList::new("Find a branch", cx)
                .with_empty("No branch matches.")
                .with_items(items, cx)
        });
        let events = cx.subscribe_in(
            &list,
            window,
            |shell, _, e: &FilterListEvent, window, cx| match *e {
                FilterListEvent::Chosen(i) => {
                    let action = shell
                        .chrome
                        .picker
                        .as_ref()
                        .and_then(|p| p.choices.get(i))
                        .filter(|c| !c.current)
                        .map(Choice::action);
                    if let Some(action) = action {
                        shell.pick(action, window, cx);
                    }
                }
                FilterListEvent::Action(_) => {}
                FilterListEvent::Dismissed => {
                    shell.close_overlay(window, cx);
                }
            },
        );
        list.update(cx, |l, cx| l.focus(window, cx));
        self.chrome.picker = Some(Picker {
            list,
            choices,
            opener,
            _events: events,
        });
        cx.notify();
    }

    fn pick(&mut self, action: OpAction, window: &mut Window, cx: &mut Context<Self>) {
        self.close_overlay(window, cx);
        self.run_op(action, cx);
    }

    fn all_choices(&self) -> Vec<Choice> {
        let locals = self.refs.locals.iter().map(|r| Choice {
            name: r.name.clone(),
            remote: false,
            current: r.is_head,
        });
        let remotes = self.refs.remotes.iter().map(|r| Choice {
            name: r.name.clone(),
            remote: true,
            current: false,
        });
        locals.chain(remotes).collect()
    }

    #[cfg(test)]
    pub fn choices(&self, cx: &gpui::App) -> Vec<Choice> {
        let Some(p) = self.chrome.picker.as_ref() else {
            return Vec::new();
        };
        let list = p.list.read(cx);
        list.shown().iter().map(|&i| p.choices[i].clone()).collect()
    }

    #[cfg(test)]
    pub fn picker_selected(&self, cx: &gpui::App) -> Option<String> {
        let p = self.chrome.picker.as_ref()?;
        let i = p.list.read(cx).selected()?;
        Some(p.choices[i].name.clone())
    }

    pub fn picker_overlay(&mut self, _: &mut Context<Self>) -> Option<AnyElement> {
        let list = self.chrome.picker.as_ref()?.list.clone();
        Some(
            div()
                .id("picker-catcher")
                .absolute()
                .inset_0()
                .occlude()
                .child(
                    div()
                        .absolute()
                        .top(px(TITLE_HEIGHT))
                        .bottom(px(space::WINDOW_MARGIN))
                        .left_0()
                        .right_0()
                        .px(px(space::WINDOW_MARGIN))
                        .flex()
                        .items_start()
                        .justify_center()
                        .child(list),
                )
                .inspect_as("picker")
                .layer()
                .into_any_element(),
        )
    }
}
