use gpui::{ClickEvent, Context, Div, FocusHandle, KeyDownEvent, Stateful, Window, prelude::*};

use crate::app::{self, Action, DiskView};
use crate::theme;
use ui_kit_gpui::focus::app_owned;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Item {
    Risky,
    Permanent,
    Cancel,
    Go,
}

impl Item {
    pub(super) fn slot(self) -> usize {
        self as usize
    }
}

fn confirm_items(view: &DiskView) -> Vec<Item> {
    let s = &view.state;
    let mut items = Vec::with_capacity(4);
    if !s.pending_risky().is_empty() {
        items.push(Item::Risky);
    }
    items.extend([Item::Permanent, Item::Cancel]);
    if s.can_confirm() && !s.busy() {
        items.push(Item::Go);
    }
    items
}

fn activate(this: &mut DiskView, item: Item, cx: &mut Context<DiskView>) {
    let Some(p) = &this.state.pending_delete else {
        return;
    };
    let action = match item {
        Item::Risky => Action::SetConfirmRisky(!p.confirm_risky),
        Item::Permanent => Action::SetPermanent(!p.permanent),
        Item::Cancel => Action::CancelDelete,
        Item::Go => Action::ConfirmDelete,
    };
    this.dispatch(action, cx);
}

pub(super) fn focusable(
    el: Stateful<Div>,
    item: Item,
    handle: &FocusHandle,
    window: &Window,
    cx: &mut Context<DiskView>,
) -> Stateful<Div> {
    let el = if handle.is_focused(window) {
        el.border_color(theme::palette().line_strong)
    } else {
        el
    };
    app_owned(el, handle)
        .on_action(cx.listener(move |this, _: &app::Space, _, cx| activate(this, item, cx)))
        .on_action(cx.listener(move |this, _: &app::Enter, _, cx| activate(this, item, cx)))
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| activate(this, item, cx)))
}

pub(super) fn on_confirm_tab(
    this: &mut DiskView,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut Context<DiskView>,
) {
    if event.keystroke.key != "tab" {
        return;
    }
    cx.stop_propagation();
    let items = confirm_items(this);
    let handles = &this.dialogs.items;
    let current = items
        .iter()
        .position(|i| handles[i.slot()].is_focused(window));
    let n = items.len();
    let next = match current {
        None => 0,
        Some(c) if event.keystroke.modifiers.shift => (c + n - 1) % n,
        Some(c) => (c + 1) % n,
    };
    window.focus(&handles[items[next].slot()], cx);
    cx.notify();
}

pub(super) fn sync_confirm_focus(
    view: &mut DiskView,
    open: bool,
    window: &mut Window,
    cx: &mut Context<DiskView>,
) {
    if view.dialogs.items.is_empty() {
        view.dialogs.items = (0..4).map(|_| cx.focus_handle()).collect();
    }
    let held = view.dialogs.items.iter().any(|h| h.is_focused(window));
    let target = if open && !view.dialogs.focus_given {
        view.dialogs.focus_given = true;
        let first = if view.state.pending_risky().is_empty() {
            Item::Cancel
        } else {
            Item::Risky
        };
        Some(view.dialogs.items[first.slot()].clone())
    } else if !open && view.dialogs.focus_given {
        view.dialogs.focus_given = false;
        held.then(|| view.focus.clone())
    } else {
        None
    };
    if let Some(handle) = target {
        cx.defer_in(window, move |_, window, cx| window.focus(&handle, cx));
    }
}
