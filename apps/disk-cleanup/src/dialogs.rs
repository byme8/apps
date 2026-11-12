use gpui::{
    AnyElement, ClickEvent, Context, Div, FocusHandle, Hsla, KeyDownEvent, PathBuilder, Role,
    SharedString, Stateful, Toggled, Window, canvas, div, point, prelude::*, px,
};

use crate::app::{self, Action, DiskView};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::motion::ease;
use ui_kit_gpui::widgets::{button, labelled, primary_button, quiet_button};
use crate::ops::format_size;
use crate::theme::{self, radius, space, text};

const MODAL_FADE: f64 = 1.0 / 12.0;
const BACKDROP: f32 = 100.0 / 255.0;
const LIST_MAX_HEIGHT: f32 = 240.0;
const LIST_ROW_HEIGHT: f32 = 22.0;
const ERRORS_WIDTH: f32 = 500.0;
const ERRORS_MAX_HEIGHT: f32 = 300.0;
const CHECK_BOX: f32 = 14.0;

#[derive(Default)]
pub struct DialogsUi {
    confirm_opened: Option<f64>,
    errors_opened: Option<f64>,
    items: Vec<FocusHandle>,
    focus_given: bool,
}

fn fade_in(opened: &mut Option<f64>, open: bool, now: f64, window: &mut Window) -> f32 {
    if !open {
        *opened = None;
        return 0.0;
    }
    let alpha = ease(now - *opened.get_or_insert(now), MODAL_FADE);
    if alpha < 1.0 {
        window.request_animation_frame();
    }
    alpha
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
        el.border_color(theme::LINE_STRONG)
    } else {
        el
    };
    el.track_focus(handle)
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

fn checkbox(id: &'static str, label: &'static str, checked: bool) -> Stateful<Div> {
    let tick = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            if !checked {
                return;
            }
            let c = bounds.center();
            let mut path = PathBuilder::stroke(px(1.6));
            path.move_to(point(c.x - px(3.5), c.y));
            path.line_to(point(c.x - px(1.0), c.y + px(2.5)));
            path.line_to(point(c.x + px(3.5), c.y - px(2.5)));
            if let Ok(path) = path.build() {
                window.paint_path(path, theme::TEXT_STRONG);
            }
        },
    )
    .size_full();
    div()
        .id(id)
        .role(Role::CheckBox)
        .aria_label(label)
        .aria_toggled(if checked { Toggled::True } else { Toggled::False })
        .flex()
        .items_center()
        .gap(px(6.0))
        .py(px(2.0))
        .px(px(4.0))
        .ml(px(-5.0))
        .rounded(px(radius::BUTTON))
        .border_1()
        .border_color(theme::tint(theme::LINE_STRONG, 0.0))
        .cursor_pointer()
        .group(id)
        .child(
            div()
                .flex_none()
                .size(px(CHECK_BOX))
                .rounded(px(3.0))
                .bg(theme::RAISED)
                .group_hover(id, |s| s.bg(theme::RAISED_HOVER))
                .child(tick),
        )
        .child(
            div()
                .text_color(theme::TEXT)
                .group_hover(id, |s| s.text_color(theme::TEXT_STRONG))
                .child(label),
        )
}

fn panel() -> gpui::Div {
    div()
        .occlude()
        .flex()
        .flex_col()
        .bg(theme::PANEL)
        .border_1()
        .border_color(theme::LINE)
        .rounded(px(radius::DIALOG))
        .p(px(space::DIALOG_PAD))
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

    let mut rows = div()
        .id("confirm-items")
        .flex()
        .flex_col()
        .max_h(px(LIST_MAX_HEIGHT))
        .overflow_y_scroll();
    for &i in &pending.items {
        rows = rows.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(space::ITEM_X))
                .h(px(LIST_ROW_HEIGHT))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(tree.path(i).display().to_string()),
                )
                .child(
                    div()
                        .flex_none()
                        .text_color(theme::TEXT_DIM)
                        .child(format_size(tree.get(i).size)),
                ),
        );
    }

    let mut body = panel()
        .w(px(space::DIALOG_WIDTH + 2.0 * space::DIALOG_PAD))
        .id("confirm-dialog")
        .role(Role::Dialog)
        .aria_label(SharedString::from(title.clone()))
        .child(
            div()
                .text_size(px(text::HEADING))
                .font_weight(theme::STRONG)
                .text_color(theme::TEXT_STRONG)
                .child(title),
        )
        .child(
            div()
                .mt(px(4.0))
                .text_color(theme::TEXT_DIM)
                .child(format!("This frees about {}.", format_size(s.pending_total()))),
        )
        .child(
            div()
                .my(px(12.0))
                .px(px(12.0))
                .py(px(8.0))
                .rounded(px(radius::INSET))
                .bg(theme::CANVAS)
                .child(rows),
        );

    if !risky.is_empty() {
        let mut warning = div().flex().flex_col().gap(px(3.0)).mb(px(4.0)).child(
            div().text_color(theme::REMOVE).child(
                "These look like system or profile folders. \
                 Deleting them can break Windows or your apps:",
            ),
        );
        for p in &risky {
            warning = warning.child(
                div()
                    .text_color(theme::REMOVE_TEXT)
                    .truncate()
                    .child(p.display().to_string()),
            );
        }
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
        ("Delete permanently", theme::REMOVE)
    } else {
        ("Move to Recycle Bin", theme::MASS)
    };
    let mut go = labelled(primary_button("confirm-go", action, fill, can), action);
    go = go.debug_selector(|| "confirm go".into());
    if can {
        go = focusable(go, Item::Go, &handles[Item::Go.slot()], window, cx);
    }
    let cancel = labelled(button("confirm-cancel", "Cancel", true), "Cancel");
    body = body
        .on_key_down(cx.listener(on_confirm_tab))
        .child(
            div()
                .mt(px(14.0))
                .flex()
                .justify_end()
                .gap(px(space::ITEM_X))
                .child(focusable(cancel, Item::Cancel, &handles[Item::Cancel.slot()], window, cx))
                .child(go),
        );

    let backdrop: Hsla = gpui::black().opacity(BACKDROP * alpha);
    Some(
        div()
            .id("confirm-backdrop")
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .bg(backdrop)
            .on_click(cx.listener(|this, _, _, cx| this.dispatch(Action::CancelDelete, cx)))
            .child(div().opacity(alpha).child(body.inspect_as("confirm-dialog").layer()))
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
                        .text_color(theme::TEXT_STRONG)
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
