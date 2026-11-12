use std::collections::HashMap;
use std::ops::Range;

use gpui::{
    AnyElement, App, Bounds, ClickEvent, Context, ElementId, Pixels, Point, Role, ScrollHandle,
    ScrollStrategy, SharedString, Subscription, Toggled, UniformListDecoration, UniformListScrollHandle, Window,
    anchored, deferred, div, point, prelude::*, px, relative, uniform_list,
};

use crate::app::{Action, DiskView};
use ui_kit_gpui::icons;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::motion::Tween;
use ui_kit_gpui::widgets::ValueUnit;
use crate::ops::format_size;
use crate::state::{AppState, COLUMN_TIMING, HIGHLIGHT_TIME};
use crate::theme::{self, layout, radius, space, text};
use crate::tree::{NodeId, Tree};

const HEADER_PAD_X: f32 = 14.0;
const HEADER_SIZE_GAP: f32 = 10.0;
const HEADER_TITLE_GAP: f32 = 12.0;
const ICON_SLOT: f32 = 30.0;
const NAME_SIZE_GAP: f32 = 10.0;
const CHEVRON_SLOT: f32 = 20.0;
const CHEVRON_PAD: f32 = 3.0;
const EMPTY_INSET: f32 = 14.0;
const MENU_WIDTH: f32 = 210.0;
const MENU_ITEM_GAP: f32 = 2.0;
const DISABLED_ALPHA: f32 = 0.5;

struct ColumnView {
    scroll: UniformListScrollHandle,
    highlight: Option<Tween>,
}

struct Menu {
    col: usize,
    parent: NodeId,
    id: NodeId,
    at: Point<Pixels>,
}

#[derive(Default)]
pub struct ColumnsUi {
    strip: ScrollHandle,
    views: HashMap<(usize, NodeId), ColumnView>,
    menu: Option<Menu>,
    keys_closing_menu: Option<Subscription>,
}

fn close_menu(view: &mut DiskView) {
    view.columns.menu = None;
}

fn open_menu(view: &mut DiskView, menu: Menu, cx: &mut Context<DiskView>) {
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

fn dismiss_menu(view: &mut DiskView) {
    if view.columns.menu.take().is_some() {
        view.close_popup = None;
    }
}

fn menu_still_valid(state: &AppState, menu: &Menu) -> bool {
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

#[derive(Clone, Copy)]
struct Col {
    index: usize,
    parent: NodeId,
    parent_size: u64,
    selected: Option<NodeId>,
    focused: bool,
    live: bool,
    grow: f32,
    highlight: Option<f32>,
}

pub fn render(view: &mut DiskView, window: &mut Window, cx: &mut Context<DiskView>) -> AnyElement {
    let scroll_to_focus = std::mem::take(&mut view.state.scroll_to_focus);
    if view
        .columns
        .menu
        .as_ref()
        .is_some_and(|m| !menu_still_valid(&view.state, m))
    {
        dismiss_menu(view);
    }
    let now = view.state.now;
    let state = &view.state;
    let ui = &mut view.columns;
    let Some(tree) = &state.tree else {
        ui.views.clear();
        return div().into_any_element();
    };
    let focus_col = state.focus_col();
    let row_h = layout::ROW_HEIGHT;
    let col_w = layout::COL_WIDTH;
    let mut animating = false;
    let mut page_rows = None;
    let mut keys = Vec::new();
    let mut strip = div()
        .id("columns")
        .flex()
        .flex_row()
        .flex_1()
        .min_w_0()
        .h_full()
        .overflow_x_scroll()
        .restrict_scroll_to_axis()
        .track_scroll(&ui.strip);
    let mut focus_span: Option<(f32, f32)> = None;
    let mut left = 0.0;

    for (index, motion) in state.columns.iter().enumerate() {
        let live = motion.live();
        let shown = motion.shown(now, &COLUMN_TIMING);
        let sliding = motion.slides || !live;
        let reveal = if sliding { col_w * shown } else { col_w };
        let reserved = if live { col_w } else { reveal };
        let opacity = if sliding { shown } else { 0.4 + 0.6 * shown };
        let parent = motion.key;
        let pnode = tree.get(parent);
        let children = state.children(parent);
        let selected = state.selection.get(index).copied();
        let focused = live && index == focus_col;
        let focus_index = selected.and_then(|s| children.iter().position(|&c| c == s));

        let key = (index, parent);
        keys.push(key);
        let cv = ui.views.entry(key).or_insert_with(|| ColumnView {
            scroll: UniformListScrollHandle::new(),
            highlight: None,
        });
        let highlight = focus_index.map(|i| {
            let target = (i as f32 * row_h) as f64;
            let tween = cv.highlight.get_or_insert_with(|| Tween::new(target, HIGHLIGHT_TIME));
            tween.set(target, now);
            animating |= tween.moving(now);
            tween.value(now) as f32
        });
        if live
            && scroll_to_focus
            && let Some(i) = focus_index
        {
            cv.scroll.scroll_to_item(i, ScrollStrategy::Nearest);
        }
        if focused && let Some(size) = cv.scroll.0.borrow().last_item_size {
            page_rows = Some(((f32::from(size.item.height) / row_h) as usize).max(1));
        }
        if live && (index == focus_col || index == focus_col + 1) {
            let span = (left, left + col_w);
            focus_span = Some(focus_span.map_or(span, |(l, _)| (l, span.1)));
        }
        left += reserved;

        let c = Col {
            index,
            parent,
            parent_size: pnode.size,
            selected,
            focused,
            live,
            grow: motion.opening(now, &COLUMN_TIMING),
            highlight,
        };
        let body = if children.is_empty() {
            div()
                .pt(px(EMPTY_INSET))
                .pl(px(EMPTY_INSET))
                .text_color(theme::TEXT_DIM)
                .child(if pnode.error {
                    "This folder could not be read."
                } else {
                    "This folder is empty."
                })
                .into_any_element()
        } else {
            let mut list = uniform_list(
                ElementId::from(("rows", parent)),
                children.len(),
                cx.processor(move |view: &mut DiskView, range: Range<usize>, _, cx| {
                    rows(&view.state, c, range, cx)
                }),
            )
            .track_scroll(&cv.scroll)
            .flex_1()
            .min_h_0();
            if focused && let Some(y) = highlight {
                list = list.with_decoration(Outline { y });
            }
            list.into_any_element()
        };
        let content = div()
            .absolute()
            .top_0()
            .left(px(reveal - col_w))
            .w(px(col_w))
            .h_full()
            .flex()
            .flex_col()
            .opacity(opacity)
            .child(header(state, tree, c, cx))
            .child(body);
        strip = strip.child(
            div().id(("column", index)).flex_none().h_full().w(px(reserved)).child(
                div()
                    .relative()
                    .h_full()
                    .w(px(reveal))
                    .overflow_hidden()
                    .child(content)
                    .child(div().absolute().top_0().right_0().w(px(1.0)).h_full().bg(theme::LINE))
                    .inspect_as("column"),
            ),
        );
    }

    ui.views.retain(|k, _| keys.contains(k));
    if scroll_to_focus && let Some((l, r)) = focus_span {
        scroll_strip_to(&ui.strip, l, r, left);
    }
    if animating {
        window.request_animation_frame();
    }

    let mut root = div().relative().flex().flex_1().min_w_0().min_h_0().child(strip);
    if let Some(menu) = &ui.menu
        && tree.is_alive(menu.id)
    {
        root = root.child(context_menu(state, tree, menu, cx));
    }
    if let Some(rows) = page_rows {
        view.state.page_rows = rows;
    }
    root.into_any_element()
}

fn scroll_strip_to(handle: &ScrollHandle, left: f32, right: f32, content: f32) {
    let width = f32::from(handle.bounds().size.width);
    if width <= 0.0 {
        return;
    }
    let current = -f32::from(handle.offset().x);
    let mut target = current;
    if right > target + width {
        target = right - width;
    }
    if left < target {
        target = left;
    }
    target = target.clamp(0.0, (content - width).max(0.0));
    if target != current {
        handle.set_offset(point(px(-target), handle.offset().y));
    }
}

fn header(state: &AppState, tree: &Tree, c: Col, cx: &mut Context<DiskView>) -> AnyElement {
    let pnode = tree.get(c.parent);
    let mode = state.sort_mode(c.parent);
    let title: SharedString = if pnode.parent.is_none() {
        tree.root_path.display().to_string().into()
    } else {
        pnode.name.clone().into()
    };
    let tip: SharedString = format!(
        "Sorted by {}. Click to sort by {}.",
        mode.describe(),
        mode.next().describe()
    )
    .into();
    let mut el = div()
        .id(("header", c.parent))
        .role(Role::Button)
        .aria_label(format!("{title}, sorted by {}", mode.describe()))
        .flex_none()
        .flex()
        .items_center()
        .h(px(layout::HEADER_HEIGHT))
        .px(px(HEADER_PAD_X))
        .bg(theme::PANEL)
        .border_b_1()
        .border_color(theme::LINE)
        .cursor_pointer()
        .hover(|s| s.bg(theme::RAISED))
        .tooltip(move |_, cx| cx.new(|_| Tip(tip.clone())).into())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_weight(theme::STRONG)
                .text_color(theme::TEXT_STRONG)
                .child(title),
        )
        .child(div().flex_none().w(px(HEADER_TITLE_GAP)))
        .child(
            div()
                .flex_none()
                .whitespace_nowrap()
                .text_size(px(text::SMALL))
                .text_color(theme::TEXT_DIM)
                .child(mode.label())
                .inspect_as("sort mode"),
        )
        .child(div().flex_none().w(px(HEADER_SIZE_GAP)))
        .child(ValueUnit::size(&format_size(pnode.size), Some(theme::TEXT_DIM)));
    if c.live {
        let folder = c.parent;
        el = el.on_click(cx.listener(move |view, ev: &ClickEvent, _, cx| {
            if ev.standard_click() {
                view.dispatch(
                    Action::CycleSort {
                        folder,
                        reveal_focus: false,
                    },
                    cx,
                );
            }
        }));
    }
    el.inspect_as("column header").into_any_element()
}

fn rows(state: &AppState, c: Col, range: Range<usize>, cx: &mut Context<DiskView>) -> Vec<AnyElement> {
    let Some(tree) = &state.tree else {
        return Vec::new();
    };
    if !tree.is_alive(c.parent) {
        return Vec::new();
    }
    let children = state.children(c.parent);
    range
        .filter_map(|i| children.get(i).map(|&id| row(state, tree, c, i, id, cx)))
        .collect()
}

fn row(
    state: &AppState,
    tree: &Tree,
    c: Col,
    index: usize,
    id: NodeId,
    cx: &mut Context<DiskView>,
) -> AnyElement {
    let row_h = layout::ROW_HEIGHT;
    let inset_x = space::ROW_INSET_X;
    let inset_y = space::ROW_INSET_Y;
    let node = tree.get(id);
    let selected = c.selected == Some(id);
    let cursor = selected && c.focused;
    let marked = state.marked.contains(&id);
    let frac = if c.parent_size > 0 {
        node.size as f32 / c.parent_size as f32
    } else {
        0.0
    };
    let size_text = format_size(node.size);
    let name: SharedString = node.name.clone().into();
    let tip_name = name.clone();
    let tip_size: SharedString = size_text.clone().into();

    let mut el = div()
        .id(("row", id))
        .debug_selector(|| format!("row {}", node.name))
        .role(Role::ListBoxOption)
        .aria_label(name.clone())
        .aria_selected(selected)
        .aria_toggled(if marked { Toggled::True } else { Toggled::False })
        .group("row")
        .relative()
        .flex_none()
        .w_full()
        .h(px(row_h))
        .px(px(inset_x))
        .py(px(inset_y))
        .overflow_hidden()
        .tooltip(move |_, cx| {
            let text = format!("{tip_name}\n{tip_size} ({:.1}% of folder)", frac * 100.0);
            cx.new(|_| Tip(text.into())).into()
        });

    if let Some(y) = c.highlight {
        let top = index as f32 * row_h;
        if (y - top).abs() < row_h {
            let fill = if c.focused { theme::SELECT } else { theme::RAISED };
            el = el.child(
                div()
                    .absolute()
                    .left(px(inset_x))
                    .right(px(inset_x))
                    .top(px(y - top + inset_y))
                    .h(px(row_h - 2.0 * inset_y))
                    .rounded(px(radius::ROW))
                    .bg(fill),
            );
        }
    }

    let mut inner = div().relative().size_full().rounded(px(radius::ROW));
    if !selected {
        inner = inner.group_hover("row", |s| s.bg(theme::PANEL));
    }
    if frac > 0.0 {
        let mark = state.mark_progress(id);
        let rest = if cursor { theme::BAR_FOCUSED } else { theme::BAR_REST };
        let hue = theme::lerp(theme::MASS, theme::REMOVE, mark);
        let strength = rest + (theme::BAR_MARKED - rest) * mark;
        inner = inner.child(
            div()
                .absolute()
                .left_0()
                .top_0()
                .h_full()
                .w(relative((frac * c.grow).clamp(0.0, 1.0)))
                .min_w(px(2.0))
                .rounded(px(radius::ROW))
                .bg(theme::tint(hue, strength)),
        );
    }

    let text_color = if cursor {
        theme::TEXT_STRONG
    } else if marked {
        theme::REMOVE_TEXT
    } else {
        theme::TEXT
    };
    let icon = if marked {
        icons::check_badge(theme::REMOVE).into_any_element()
    } else if node.is_dir {
        icons::folder().into_any_element()
    } else {
        icons::file().into_any_element()
    };
    let label: SharedString = if node.error {
        format!("{}  ⚠", node.name).into()
    } else {
        name
    };
    let mut chevron = div()
        .flex_none()
        .flex()
        .items_center()
        .w(px(CHEVRON_SLOT))
        .pl(px(CHEVRON_PAD));
    if node.is_dir {
        let color = if cursor { theme::TEXT_STRONG } else { theme::LINE_STRONG };
        chevron = chevron.child(icons::chevron(color));
    }
    inner = inner.child(
        div()
            .relative()
            .flex()
            .items_center()
            .size_full()
            .child(
                div()
                    .flex_none()
                    .flex()
                    .justify_center()
                    .items_center()
                    .w(px(ICON_SLOT))
                    .child(icon),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(text_color)
                    .child(label)
                    .inspect_as("row name"),
            )
            .child(div().flex_none().w(px(NAME_SIZE_GAP)))
            .child(
                ValueUnit::size(&size_text, cursor.then_some(theme::TEXT_STRONG))
                    .inspect_as("row size"),
            )
            .child(chevron),
    );
    el = el.child(inner);

    if c.live {
        let col = c.index;
        let parent = c.parent;
        let is_dir = node.is_dir;
        el = el
            .on_click(cx.listener(move |view, ev: &ClickEvent, _, cx| {
                if !ev.standard_click() {
                    return;
                }
                view.dispatch(Action::Select { col, id }, cx);
                if ev.click_count() == 2 {
                    let open = if is_dir {
                        Action::FocusHere(id)
                    } else {
                        Action::Open(id)
                    };
                    view.dispatch(open, cx);
                }
            }))
            .on_aux_click(cx.listener(move |view, ev: &ClickEvent, _, cx| {
                if ev.is_secondary() {
                    let menu = Menu {
                        col,
                        parent,
                        id,
                        at: ev.position(),
                    };
                    view.dispatch(Action::Select { col, id }, cx);
                    open_menu(view, menu, cx);
                }
            }));
    }
    el.into_any_element()
}

fn context_menu(state: &AppState, tree: &Tree, menu: &Menu, cx: &mut Context<DiskView>) -> AnyElement {
    let id = menu.id;
    let node = tree.get(id);
    let busy = state.busy();
    let mut items: Vec<AnyElement> = vec![
        menu_item("Open", Action::Open(id), true, None, cx),
        menu_item("Show in Explorer", Action::Reveal(id), true, None, cx),
        menu_item("Copy path", Action::CopyPath(id), true, None, cx),
    ];
    if node.is_dir {
        items.push(menu_item("Show as root column", Action::FocusHere(id), true, None, cx));
        items.push(menu_item("Rescan folder", Action::Rescan(id), !busy, None, cx));
    }
    items.push(
        div()
            .h(px(1.0))
            .my(px(space::ITEM_Y / 2.0))
            .bg(theme::LINE)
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
        Some(theme::REMOVE),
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
        .bg(theme::PANEL)
        .border_1()
        .border_color(theme::LINE)
        .rounded(px(radius::MENU))
        .font_family(theme::fonts(cx).body.clone())
        .text_size(px(text::BODY))
        .text_color(theme::TEXT)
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
        .border_color(theme::tint(theme::LINE_STRONG, 0.0))
        .whitespace_nowrap()
        .text_color(color.unwrap_or(theme::TEXT))
        .child(label);
    if !enabled {
        return el.opacity(DISABLED_ALPHA).into_any_element();
    }
    let action = std::cell::Cell::new(Some(action));
    el.cursor_pointer()
        .hover(|s| {
            s.bg(theme::RAISED_HOVER)
                .border_color(theme::LINE_STRONG)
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

struct Outline {
    y: f32,
}

impl UniformListDecoration for Outline {
    fn compute(
        &self,
        _: Range<usize>,
        _: Bounds<Pixels>,
        _: Point<Pixels>,
        _: Pixels,
        _: usize,
        _: &mut Window,
        _: &mut App,
    ) -> AnyElement {
        let inset_x = space::ROW_INSET_X;
        let inset_y = space::ROW_INSET_Y;
        div()
            .relative()
            .size_full()
            .child(
                div()
                    .absolute()
                    .left(px(inset_x))
                    .right(px(inset_x))
                    .top(px(self.y + inset_y))
                    .h(px(layout::ROW_HEIGHT - 2.0 * inset_y))
                    .rounded(px(radius::ROW))
                    .border_1()
                    .border_color(theme::LINE_STRONG),
            )
            .into_any_element()
    }
}

struct Tip(SharedString);

impl Render for Tip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .p(px(space::MENU_MARGIN))
            .bg(theme::PANEL)
            .border_1()
            .border_color(theme::LINE)
            .rounded(px(radius::MENU))
            .font_family(theme::fonts(cx).body.clone())
            .text_size(px(text::BODY))
            .text_color(theme::TEXT)
            .child(self.0.clone())
    }
}
