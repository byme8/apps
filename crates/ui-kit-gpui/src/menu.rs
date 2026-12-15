use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    Anchor, AnyElement, App, Bounds, ClickEvent, Context, DismissEvent, EventEmitter, FocusHandle,
    Focusable, KeyBinding, KeyDownEvent, MouseButton, Pixels, Point, Role, ScrollHandle,
    SharedString, Toggled, Window, actions, anchored, canvas, deferred, div, point, prelude::*, px,
};
use std::time::Instant;

use crate::icons;
use crate::menu_nav;
use crate::motion;
use crate::theme::{self, palette, radius, space, stroke, text};
use crate::widgets::tip;

pub const KEY_CONTEXT: &str = "UiKitContextMenu";
pub const MENU_MIN_WIDTH: f32 = 180.0;
pub const MENU_ITEM_GAP: f32 = 0.0;
pub const SUBMENU_GAP: f32 = 2.0;
pub const CHECK_GAP: f32 = 6.0;
pub const LABEL_MAX_WIDTH: f32 = 320.0;
pub const ANCHOR_GAP: f32 = 2.0;
pub const FADE: f64 = 0.12;
const SUBMENU_PRIORITY: usize = 2;

actions!(
    ui_kit_context_menu,
    [
        Dismiss,
        DismissAll,
        SelectNext,
        SelectPrev,
        SelectFirst,
        SelectLast,
        Confirm,
        OpenSubmenu,
        CloseSubmenu
    ]
);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("escape", Dismiss, Some(KEY_CONTEXT)),
        KeyBinding::new("tab", DismissAll, Some(KEY_CONTEXT)),
        KeyBinding::new("shift-tab", DismissAll, Some(KEY_CONTEXT)),
        KeyBinding::new("down", SelectNext, Some(KEY_CONTEXT)),
        KeyBinding::new("up", SelectPrev, Some(KEY_CONTEXT)),
        KeyBinding::new("home", SelectFirst, Some(KEY_CONTEXT)),
        KeyBinding::new("end", SelectLast, Some(KEY_CONTEXT)),
        KeyBinding::new("enter", Confirm, Some(KEY_CONTEXT)),
        KeyBinding::new("space", Confirm, Some(KEY_CONTEXT)),
        KeyBinding::new("right", OpenSubmenu, Some(KEY_CONTEXT)),
        KeyBinding::new("left", CloseSubmenu, Some(KEY_CONTEXT)),
    ]);
}

pub type MenuAction = Rc<dyn Fn(&mut Window, &mut App)>;

enum Kind {
    Action(MenuAction),
    Submenu(Vec<MenuItem>),
    Separator,
}

pub struct MenuItem {
    label: SharedString,
    enabled: bool,
    kind: Kind,
    check: Option<bool>,
    shortcut: Option<SharedString>,
    tooltip: Option<SharedString>,
}

impl MenuItem {
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    pub fn checked(mut self, on: bool) -> Self {
        self.check = Some(on);
        self
    }

    pub fn shortcut(mut self, keys: impl Into<SharedString>) -> Self {
        self.shortcut = Some(keys.into());
        self
    }

    pub fn action(
        label: impl Into<SharedString>,
        enabled: bool,
        action: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            enabled,
            kind: Kind::Action(Rc::new(action)),
            check: None,
            shortcut: None,
            tooltip: None,
        }
    }

    pub fn submenu(label: impl Into<SharedString>, enabled: bool, items: Vec<MenuItem>) -> Self {
        Self {
            label: label.into(),
            enabled,
            kind: Kind::Submenu(items),
            check: None,
            shortcut: None,
            tooltip: None,
        }
    }

    pub fn separator() -> Self {
        Self {
            label: SharedString::default(),
            enabled: false,
            kind: Kind::Separator,
            check: None,
            shortcut: None,
            tooltip: None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Place {
    At(Point<Pixels>),
    Below(Bounds<Pixels>),
}

pub struct ContextMenu {
    place: Place,
    opened: Instant,
    items: Vec<MenuItem>,
    open: Vec<usize>,
    peek: bool,
    cursor: Option<usize>,
    closing: bool,
    focus_handle: FocusHandle,
    restore: Option<FocusHandle>,
    scroll: Vec<(Vec<usize>, ScrollHandle)>,
    parent_rows: ParentRows,
}

type ParentRows = Rc<RefCell<Vec<(Vec<usize>, Bounds<Pixels>)>>>;

impl EventEmitter<DismissEvent> for ContextMenu {}

impl Focusable for ContextMenu {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl ContextMenu {
    pub fn new(
        at: Point<Pixels>,
        items: Vec<MenuItem>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::placed(Place::At(at), items, window, cx)
    }

    pub fn anchored_to(
        button: Bounds<Pixels>,
        items: Vec<MenuItem>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::placed(Place::Below(button), items, window, cx)
    }

    fn placed(
        place: Place,
        items: Vec<MenuItem>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus_handle = cx.focus_handle();
        let restore = window.focused(cx);
        window.focus(&focus_handle, cx);
        let mut menu = Self {
            place,
            opened: Instant::now(),
            items,
            open: Vec::new(),
            peek: false,
            cursor: None,
            closing: false,
            focus_handle,
            restore,
            scroll: Vec::new(),
            parent_rows: Rc::default(),
        };
        if window.last_input_was_keyboard() {
            menu.cursor = menu_nav::first(&menu.slots());
        }
        menu
    }

    fn level(&self) -> usize {
        self.open.len() - usize::from(self.peek)
    }

    fn slots(&self) -> Vec<Option<&str>> {
        self.items_at(&self.open[..self.level()])
            .iter()
            .map(|item| {
                (item.enabled && !matches!(item.kind, Kind::Separator))
                    .then_some(item.label.as_ref())
            })
            .collect()
    }

    fn move_cursor(
        &mut self,
        pick: impl FnOnce(&[Option<&str>], Option<usize>) -> Option<usize>,
        cx: &mut Context<Self>,
    ) {
        let next = pick(&self.slots(), self.cursor);
        if next.is_some() && next != self.cursor {
            if self.peek {
                self.open.pop();
                self.peek = false;
            }
            self.cursor = next;
            self.reveal_cursor();
            cx.notify();
        }
    }

    fn scroll_handle(&mut self, path: &[usize]) -> ScrollHandle {
        if let Some((_, handle)) = self.scroll.iter().find(|(p, _)| p == path) {
            return handle.clone();
        }
        let handle = ScrollHandle::new();
        self.scroll.push((path.to_vec(), handle.clone()));
        handle
    }

    fn reveal_cursor(&mut self) {
        if let Some(i) = self.cursor {
            let path = self.open[..self.level()].to_vec();
            self.scroll_handle(&path).scroll_to_item(i);
        }
    }

    fn enter_submenu_hovered(&mut self, i: usize) {
        self.open.push(i);
        self.peek = true;
        self.cursor = Some(i);
    }

    fn open_submenu(&mut self, cx: &mut Context<Self>) {
        let Some(i) = self.cursor else { return };
        let level = self.level();
        if matches!(
            self.items_at(&self.open[..level])
                .get(i)
                .map(|item| &item.kind),
            Some(Kind::Submenu(_))
        ) {
            self.open.truncate(level);
            self.open.push(i);
            self.peek = false;
            self.cursor = menu_nav::first(&self.slots());
            self.reveal_cursor();
            cx.notify();
        }
    }

    fn close_submenu(&mut self, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.peek) {
            self.open.pop();
            cx.notify();
        } else if let Some(parent) = self.open.pop() {
            self.cursor = Some(parent);
            self.reveal_cursor();
            cx.notify();
        }
    }

    fn escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.open.is_empty() {
            self.dismiss(window, cx);
        } else {
            self.close_submenu(cx);
        }
    }

    fn confirm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(i) = self.cursor else { return };
        let action = match self
            .items_at(&self.open[..self.level()])
            .get(i)
            .map(|item| &item.kind)
        {
            Some(Kind::Action(action)) => action.clone(),
            Some(Kind::Submenu(_)) => return self.open_submenu(cx),
            _ => return,
        };
        self.dismiss(window, cx);
        action(window, cx);
    }

    fn type_ahead(&mut self, ch: char, cx: &mut Context<Self>) {
        self.move_cursor(|slots, cur| menu_nav::type_ahead(slots, cur, ch), cx);
    }

    pub fn dismiss(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(restore) = self.restore.take() {
            window.focus(&restore, cx);
        }
        cx.emit(DismissEvent);
    }

    fn items_at(&self, path: &[usize]) -> &[MenuItem] {
        let mut items = self.items.as_slice();
        for &i in path {
            match items.get(i).map(|item| &item.kind) {
                Some(Kind::Submenu(sub)) => items = sub,
                _ => return &[],
            }
        }
        items
    }

    fn panel(&self, path: Vec<usize>, max_height: Pixels, cx: &mut Context<Self>) -> AnyElement {
        let p = palette();
        let depth = path.len();
        let scroll = self
            .scroll
            .iter()
            .find(|(open, _)| *open == path)
            .map_or_else(ScrollHandle::new, |(_, handle)| handle.clone());
        let items = self.items_at(&path);
        let checks = items.iter().any(|item| item.check.is_some());
        let mut panel = div()
            .id(SharedString::from(format!("context-menu-{path:?}")))
            .role(Role::Menu)
            .debug_selector(|| format!("menu panel {path:?}"))
            .occlude()
            .flex()
            .flex_col()
            .gap(px(MENU_ITEM_GAP))
            .min_w(px(MENU_MIN_WIDTH))
            .max_h(max_height)
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .p(px(space::MENU_MARGIN))
            .bg(p.raised)
            .border_1()
            .border_color(edge())
            .shadow(crate::elevation::menu())
            .rounded(px(radius::MENU))
            .font_family(theme::fonts(cx).body.clone())
            .text_size(px(text::BODY))
            .text_color(p.text)
            .whitespace_nowrap();
        for (i, item) in items.iter().enumerate() {
            let mut here = path.clone();
            here.push(i);
            if let Kind::Separator = item.kind {
                panel = panel.child(
                    div()
                        .flex_none()
                        .h(px(stroke::HAIRLINE))
                        .my(px(space::ITEM_Y / 2.0))
                        .bg(p.line),
                );
                continue;
            }
            let expanded = self.open.get(depth) == Some(&i) && self.open.len() > depth;
            let is_sub = matches!(item.kind, Kind::Submenu(_));
            let lit = expanded || (depth == self.level() && self.cursor == Some(i));
            let on = item.check == Some(true);
            let label = div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(CHECK_GAP))
                .when(checks, |d| {
                    d.child(
                        div()
                            .flex_none()
                            .size(px(icons::ICON_BOX))
                            .when(on, |d| d.child(icons::check(p.text_strong))),
                    )
                })
                .child(
                    div()
                        .debug_selector(|| format!("menu label {}", item.label))
                        .min_w_0()
                        .max_w(px(LABEL_MAX_WIDTH))
                        .truncate()
                        .child(item.label.clone()),
                );
            let mut row = div()
                .id(SharedString::from(format!("context-menu-item-{here:?}")))
                .role(Role::MenuItem)
                .aria_label(item.label.clone())
                .debug_selector(|| format!("menu {}", item.label))
                .relative()
                .flex_none()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(space::MENU_SHORTCUT_GAP))
                .w_full()
                .h(px(space::CONTROL_HEIGHT))
                .px(px(space::ITEM_X))
                .rounded(px(radius::ROW))
                .when_some(item.check, |d, on| {
                    d.aria_toggled(if on { Toggled::True } else { Toggled::False })
                })
                .child(label)
                .when_some(item.tooltip.clone(), |d, text| d.tooltip(tip(text)))
                .when_some(item.shortcut.clone(), |d, keys| {
                    d.child(div().flex_none().text_color(p.text_dim).child(keys))
                })
                .when(is_sub, |d| {
                    d.aria_expanded(expanded).child(icons::chevron(p.text_dim))
                });
            if !item.enabled {
                panel = panel.child(row.opacity(theme::DISABLED_ALPHA));
                continue;
            }
            row = row
                .cursor_pointer()
                .when(lit, |d| d.bg(p.raised_hover).text_color(p.text_strong))
                .active(move |s| s.bg(p.select))
                .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                    if *hovered {
                        this.open.truncate(depth);
                        this.peek = false;
                        if is_sub {
                            this.enter_submenu_hovered(i);
                        } else {
                            this.cursor = Some(i);
                        }
                        cx.notify();
                    }
                }));
            match &item.kind {
                Kind::Action(action) => {
                    let action = action.clone();
                    row = row.on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.dismiss(window, cx);
                        action(window, cx);
                    }));
                }
                Kind::Submenu(_) => {
                    row = row.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.open.truncate(depth);
                        this.peek = false;
                        this.enter_submenu_hovered(i);
                        cx.notify();
                    }));
                    if expanded {
                        let rows = self.parent_rows.clone();
                        let key = here.clone();
                        let recorder = canvas(
                            move |bounds, window, _| {
                                let mut rows = rows.borrow_mut();
                                let known = rows.iter().position(|(path, _)| *path == key);
                                match known {
                                    Some(at) if rows[at].1 == bounds => {}
                                    Some(at) => {
                                        rows[at].1 = bounds;
                                        window.request_animation_frame();
                                    }
                                    None => {
                                        rows.push((key.clone(), bounds));
                                        window.request_animation_frame();
                                    }
                                }
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .inset_0();
                        let target = self
                            .parent_rows
                            .borrow()
                            .iter()
                            .find(|(p, _)| *p == here)
                            .map(|(_, b)| *b);
                        let gap = space::MENU_MARGIN + SUBMENU_GAP;
                        let lift = -(space::MENU_MARGIN + stroke::HAIRLINE);
                        row = row.child(recorder);
                        if let Some(row_bounds) = target {
                            let submenu = anchored()
                                .snap_to_window_with_margin(px(space::MENU_MARGIN))
                                .attach(row_bounds, Anchor::TopRight)
                                .anchor(Anchor::TopLeft)
                                .offset(point(px(gap), px(lift)));
                            row = row.child(
                                deferred(submenu.child(self.panel(here, max_height, cx)))
                                    .with_priority(SUBMENU_PRIORITY + depth),
                            );
                        }
                    }
                }
                Kind::Separator => {}
            }
            panel = panel.child(row);
        }
        panel.into_any_element()
    }
}

impl Render for ContextMenu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let open = &self.open;
        self.scroll.retain(|(path, _)| open.starts_with(path));
        self.parent_rows
            .borrow_mut()
            .retain(|(path, _)| open.starts_with(path));
        for level in 0..=self.open.len() {
            let path = self.open[..level].to_vec();
            self.scroll_handle(&path);
        }
        let margin = px(space::MENU_MARGIN);
        let max_height = match self.place {
            Place::At(_) => viewport.height - margin * 2.0,
            Place::Below(button) => {
                let below = viewport.height - margin - button.bottom() - px(ANCHOR_GAP);
                let above = button.top() - px(ANCHOR_GAP) - margin;
                below.max(above).max(px(space::CONTROL_HEIGHT))
            }
        };
        let shown = motion::ease(self.opened.elapsed().as_secs_f64(), FADE);
        if shown < 1.0 {
            window.request_animation_frame();
        }
        let catcher = div()
            .id("context-menu-outside")
            .absolute()
            .top_0()
            .left_0()
            .w(viewport.width)
            .h(viewport.height)
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|this, _, window, cx| this.dismiss(window, cx)),
            );
        let catcher = [MouseButton::Left, MouseButton::Middle].into_iter().fold(
            catcher,
            |catcher, button| {
                catcher
                    .on_mouse_down(
                        button,
                        cx.listener(|this, _, _, cx| {
                            cx.stop_propagation();
                            this.closing = true;
                            cx.notify();
                        }),
                    )
                    .on_mouse_up(
                        button,
                        cx.listener(|this, _, window, cx| {
                            if this.closing {
                                cx.stop_propagation();
                                this.dismiss(window, cx);
                            }
                        }),
                    )
                    .on_mouse_up_out(
                        button,
                        cx.listener(|this, _, window, cx| {
                            if this.closing {
                                this.dismiss(window, cx);
                            }
                        }),
                    )
            },
        );
        let menu =
            (!self.closing).then(|| {
                let placed = match self.place {
                    Place::At(at) => anchored().position(at),
                    Place::Below(button) => anchored()
                        .anchor(Anchor::TopRight)
                        .attach(button, Anchor::BottomRight)
                        .offset(point(px(0.0), px(ANCHOR_GAP))),
                };
                placed.snap_to_window_with_margin(margin).child(
                    div()
                        .opacity(shown)
                        .child(self.panel(Vec::new(), max_height, cx)),
                )
            });
        deferred(
            anchored().position(point(px(0.0), px(0.0))).child(
                div()
                    .key_context(KEY_CONTEXT)
                    .track_focus(&self.focus_handle)
                    .on_action(cx.listener(|this, _: &Dismiss, window, cx| this.escape(window, cx)))
                    .on_action(
                        cx.listener(|this, _: &DismissAll, window, cx| this.dismiss(window, cx)),
                    )
                    .on_action(cx.listener(|this, _: &SelectNext, _, cx| {
                        this.move_cursor(|s, c| menu_nav::step(s, c, true), cx)
                    }))
                    .on_action(cx.listener(|this, _: &SelectPrev, _, cx| {
                        this.move_cursor(|s, c| menu_nav::step(s, c, false), cx)
                    }))
                    .on_action(cx.listener(|this, _: &SelectFirst, _, cx| {
                        this.move_cursor(|s, _| menu_nav::first(s), cx)
                    }))
                    .on_action(cx.listener(|this, _: &SelectLast, _, cx| {
                        this.move_cursor(|s, _| menu_nav::last(s), cx)
                    }))
                    .on_action(
                        cx.listener(|this, _: &Confirm, window, cx| this.confirm(window, cx)),
                    )
                    .on_action(cx.listener(|this, _: &OpenSubmenu, _, cx| this.open_submenu(cx)))
                    .on_action(cx.listener(|this, _: &CloseSubmenu, _, cx| this.close_submenu(cx)))
                    .on_key_down(cx.listener(|this, e: &KeyDownEvent, _, cx| {
                        let m = &e.keystroke.modifiers;
                        let mut chars = e
                            .keystroke
                            .key_char
                            .as_deref()
                            .unwrap_or(&e.keystroke.key)
                            .chars();
                        if let (Some(ch), None) = (chars.next(), chars.next())
                            && !m.control
                            && !m.alt
                            && !m.platform
                        {
                            this.type_ahead(ch, cx);
                        }
                    }))
                    .child(catcher)
                    .children(menu),
            ),
        )
        .with_priority(1)
    }
}

pub fn edge() -> gpui::Rgba {
    theme::tint(palette().line_strong, theme::fills().window_outline)
}
