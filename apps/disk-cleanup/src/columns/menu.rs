use gpui::{
    AnyElement, ClickEvent, Context, Pixels, Point, anchored, deferred, div, prelude::*, px,
};

use crate::app::{Action, DiskView};
use crate::state::AppState;
use crate::theme::{self, radius, space, text};
use crate::tree::{NodeId, Tree};
use ui_kit_gpui::inspect::InspectExt;

const MENU_WIDTH: f32 = 210.0;
const MENU_ITEM_GAP: f32 = 2.0;

pub(super) struct Menu {
    pub(super) col: usize,
    pub(super) parent: NodeId,
    pub(super) id: NodeId,
    pub(super) at: Point<Pixels>,
}

fn close_menu(view: &mut DiskView) {
    view.columns.menu = None;
}

pub(super) fn open_menu(view: &mut DiskView, menu: Menu, cx: &mut Context<DiskView>) {
    view.columns.menu = Some(menu);
    view.close_popup = Some(close_menu);
    if view.columns.keys_closing_menu.is_none() {
        view.columns.keys_closing_menu = Some(cx.observe_keystrokes(|view, _, _, cx| {
            if view.columns.menu.is_some() {
                dismiss_menu(view);
                cx.notify();
            }
        }));
    }
}

pub(super) fn dismiss_menu(view: &mut DiskView) {
    if view.columns.menu.take().is_some() {
        view.close_popup = None;
    }
}

pub(super) fn menu_still_valid(state: &AppState, menu: &Menu) -> bool {
    let Some(tree) = &state.tree else {
        return false;
    };
    state.pending_delete.is_none()
        && tree.is_alive(menu.id)
        && tree.get(menu.id).parent == Some(menu.parent)
        && state
            .columns
            .get(menu.col)
            .is_some_and(|c| c.live() && c.key == menu.parent)
}

pub(super) fn context_menu(
    state: &AppState,
    tree: &Tree,
    menu: &Menu,
    cx: &mut Context<DiskView>,
) -> AnyElement {
    let id = menu.id;
    let node = tree.get(id);
    let busy = state.busy();
    let mut items: Vec<AnyElement> = vec![
        menu_item("Open", Action::Open(id), true, None, cx),
        menu_item("Show in Explorer", Action::Reveal(id), true, None, cx),
        menu_item("Copy path", Action::CopyPath(id), true, None, cx),
    ];
    if node.is_dir {
        items.push(menu_item(
            "Show as root column",
            Action::FocusHere(id),
            true,
            None,
            cx,
        ));
        items.push(menu_item(
            "Rescan folder",
            Action::Rescan(id),
            !busy,
            None,
            cx,
        ));
    }
    items.push(
        div()
            .h(px(1.0))
            .my(px(space::ITEM_Y / 2.0))
            .bg(theme::palette().line)
            .into_any_element(),
    );
    let mark = if state.marked.contains(&id) {
        "Unmark"
    } else {
        "Mark for removal"
    };
    items.push(menu_item(mark, Action::ToggleMark(id), true, None, cx));
    items.push(menu_item(
        "Move to Recycle Bin…",
        Action::Delete(vec![id], false),
        !busy,
        None,
        cx,
    ));
    items.push(menu_item(
        "Delete permanently…",
        Action::Delete(vec![id], true),
        !busy,
        Some(theme::palette().danger),
        cx,
    ));

    let panel = div()
        .id("row-menu")
        .occlude()
        .flex()
        .flex_col()
        .gap(px(MENU_ITEM_GAP))
        .min_w(px(MENU_WIDTH))
        .p(px(space::MENU_MARGIN))
        .bg(theme::palette().panel)
        .border_1()
        .border_color(theme::palette().line)
        .rounded(px(radius::MENU))
        .font_family(theme::fonts(cx).body.clone())
        .text_size(px(text::BODY))
        .text_color(theme::palette().text)
        .on_mouse_down_out(cx.listener(|view, _, _, cx| {
            dismiss_menu(view);
            cx.notify();
        }))
        .children(items)
        .inspect_as("row menu")
        .layer();
    deferred(
        anchored()
            .position(menu.at)
            .snap_to_window_with_margin(px(space::MENU_MARGIN))
            .child(panel),
    )
    .with_priority(1)
    .into_any_element()
}

fn menu_item(
    label: &'static str,
    action: Action,
    enabled: bool,
    color: Option<gpui::Rgba>,
    cx: &mut Context<DiskView>,
) -> AnyElement {
    let el = div()
        .id(label)
        .flex()
        .items_center()
        .w_full()
        .h(px(space::CONTROL_HEIGHT))
        .px(px(space::BUTTON_PAD_X))
        .rounded(px(radius::BUTTON))
        .border_1()
        .border_color(theme::tint(theme::palette().line_strong, 0.0))
        .whitespace_nowrap()
        .text_color(color.unwrap_or(theme::palette().text))
        .child(label);
    if !enabled {
        return el.opacity(theme::DISABLED_ALPHA).into_any_element();
    }
    let action = std::cell::Cell::new(Some(action));
    el.cursor_pointer()
        .hover(|s| {
            s.bg(theme::palette().raised_hover)
                .border_color(theme::palette().line_strong)
        })
        .on_click(cx.listener(move |view, _: &ClickEvent, _, cx| {
            dismiss_menu(view);
            if let Some(action) = action.take() {
                view.dispatch(action, cx);
            } else {
                cx.notify();
            }
        }))
        .into_any_element()
}
