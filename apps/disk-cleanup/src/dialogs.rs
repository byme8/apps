use gpui::{
    AnyElement, ClickEvent, Context, Div, FocusHandle, KeyDownEvent, Role, Stateful, Window, div,
    prelude::*, px,
};

use crate::app::{self, Action, DiskView};
use ui_kit_gpui::dialog::{self as kit, checkbox, fade_in, panel};
use ui_kit_gpui::focus::app_owned;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::widgets::{button, labelled, primary_button, quiet_button};
use crate::ops::format_size;
use crate::theme::{self, text};

const ERRORS_WIDTH: f32 = 500.0;
const ERRORS_MAX_HEIGHT: f32 = 300.0;

#[derive(Default)]
pub struct DialogsUi {
    confirm_opened: Option<f64>,
    errors_opened: Option<f64>,
    items: Vec<FocusHandle>,
    focus_given: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Item {
    Risky,
    Permanent,
    Cancel,
    Go,
}

impl Item {
    fn slot(self) -> usize {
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

fn focusable(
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

fn on_confirm_tab(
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

fn sync_confirm_focus(view: &mut DiskView, open: bool, window: &mut Window, cx: &mut Context<DiskView>) {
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

fn confirm(
    view: &DiskView,
    alpha: f32,
    window: &Window,
    cx: &mut Context<DiskView>,
) -> Option<AnyElement> {
    let s = &view.state;
    let handles = &view.dialogs.items;
    let (pending, tree) = (s.pending_delete.as_ref()?, s.tree.as_ref()?);
    let n = pending.items.len();
    let noun = if n == 1 { "item" } else { "items" };
    let title = if pending.permanent {
        format!("Delete {n} {noun} permanently?")
    } else {
        format!("Move {n} {noun} to the Recycle Bin?")
    };
    let risky = s.pending_risky();
    let can = s.can_confirm() && !s.busy();

    let items = pending
        .items
        .iter()
        .map(|&i| (tree.path(i).display().to_string(), format_size(tree.get(i).size)));
    let mut body = kit::confirm_panel("confirm-dialog", title)
        .child(kit::subtitle(format!(
            "This frees about {}.",
            format_size(s.pending_total())
        )))
        .child(kit::item_list("confirm-items", items));

    if !risky.is_empty() {
        let warning = kit::warning(
            "These look like system or profile folders. \
             Deleting them can break Windows or your apps:",
            risky.iter().map(|p| p.display().to_string()),
        );
        let risky_box = checkbox(
            "confirm-risky",
            "I understand, delete them anyway",
            pending.confirm_risky,
        );
        body = body
            .child(warning)
            .child(focusable(risky_box, Item::Risky, &handles[Item::Risky.slot()], window, cx));
    }

    let permanent = pending.permanent;
    let permanent_box = checkbox(
        "confirm-permanent",
        "Delete permanently, skipping the Recycle Bin",
        permanent,
    );
    body = body.child(focusable(
        permanent_box,
        Item::Permanent,
        &handles[Item::Permanent.slot()],
        window,
        cx,
    ));

    let (action, fill) = if permanent {
        ("Delete permanently", theme::palette().danger)
    } else {
        ("Move to Recycle Bin", theme::palette().accent)
    };
    let mut go = labelled(primary_button("confirm-go", action, fill, can), action);
    go = go.debug_selector(|| "confirm go".into());
    if can {
        go = focusable(go, Item::Go, &handles[Item::Go.slot()], window, cx);
    }
    let cancel = labelled(button("confirm-cancel", "Cancel", true), "Cancel");
    body = body.on_key_down(cx.listener(on_confirm_tab)).child(
        kit::actions()
            .child(focusable(cancel, Item::Cancel, &handles[Item::Cancel.slot()], window, cx))
            .child(go),
    );

    Some(
        kit::backdrop("confirm-backdrop", alpha, body.inspect_as("confirm-dialog").layer())
            .on_click(cx.listener(|this, _, _, cx| this.dispatch(Action::CancelDelete, cx)))
            .inspect_as("confirm backdrop")
            .layer()
            .into_any_element(),
    )
}

fn errors(view: &DiskView, alpha: f32, cx: &mut Context<DiskView>) -> AnyElement {
    let mut list = div()
        .id("error-list")
        .flex()
        .flex_col()
        .gap(px(3.0))
        .max_h(px(ERRORS_MAX_HEIGHT))
        .overflow_y_scroll();
    for e in &view.state.errors {
        list = list.child(div().child(e.clone()));
    }
    let window = panel()
        .w(px(ERRORS_WIDTH))
        .gap(px(10.0))
        .id("errors-window")
        .role(Role::Dialog)
        .aria_label("Errors")
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(text::SECTION))
                        .font_weight(theme::STRONG)
                        .text_color(theme::palette().text_strong)
                        .child("Errors"),
                )
                .child(
                    labelled(quiet_button("errors-close", "Close", true), "Close")
                        .on_click(
                            cx.listener(|this, _, _, cx| this.dispatch(Action::ShowErrors(false), cx)),
                        ),
                ),
        )
        .child(list)
        .child(
            div().flex().child(
                labelled(button("errors-clear", "Clear", true), "Clear")
                    .on_click(cx.listener(|this, _, _, cx| this.dispatch(Action::ClearErrors, cx))),
            ),
        );
    div()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .child(div().opacity(alpha).child(window.inspect_as("errors-window").layer()))
        .into_any_element()
}

pub fn render(view: &mut DiskView, window: &mut Window, cx: &mut Context<DiskView>) -> AnyElement {
    let now = view.now();
    let s = &view.state;
    let confirm_open = s.pending_delete.is_some() && s.tree.is_some();
    let errors_open = s.show_errors && !s.errors.is_empty();
    let confirm_alpha = fade_in(&mut view.dialogs.confirm_opened, confirm_open, now, window);
    let errors_alpha = fade_in(&mut view.dialogs.errors_opened, errors_open, now, window);

    let mut layer = div().absolute().inset_0();
    if errors_open {
        layer = layer.child(errors(view, errors_alpha, cx));
    }
    sync_confirm_focus(view, confirm_open, window, cx);
    if let Some(dialog) = confirm(view, confirm_alpha, window, cx) {
        layer = layer.child(dialog);
    }
    if !confirm_open && !errors_open {
        return div().into_any_element();
    }
    layer.into_any_element()
}
