mod parts;
mod tip_below;

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    App, Bounds, ClickEvent, Context, DismissEvent, Div, Entity, KeyBinding, MouseButton,
    MouseDownEvent, Pixels, SharedString, Stateful, Subscription, Task, Window, actions, canvas,
    div, point, prelude::*, px,
};
use ui_kit_gpui::menu::{ANCHOR_GAP, ContextMenu};
use ui_kit_gpui::theme::{palette, radius, space, stroke};
use ui_kit_gpui::{glyph, icons};

use self::parts::{folder_label, heading, mark};
use self::tip_below::tip_below;
use super::Shell;
use crate::ui::pressable::pressable;
use crate::ui::sidebar::model::title_of;

const KEY_CONTEXT: &str = "HarnessTitle";
const GROUP: &str = "title-group";
const DOUBLE_CLICK_WAIT: Duration = Duration::from_millis(250);
const BUTTON_HEIGHT: f32 = 28.0;
const BUTTON_PAD: f32 = 6.0;
const CARET: f32 = 12.0;
const CARET_GAP: f32 = 4.0;

actions!(harness_title, [RenameOpenThread, OpenTitleMenu]);

pub fn bind_keys(cx: &mut App) {
    let context = Some(KEY_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("f2", RenameOpenThread, context),
        KeyBinding::new("shift-f10", OpenTitleMenu, context),
        KeyBinding::new("menu", OpenTitleMenu, context),
    ]);
}

#[derive(Default)]
pub(super) struct Title {
    wait: Option<Task<()>>,
    menu: Option<(Entity<ContextMenu>, Subscription)>,
    place: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl Shell {
    pub(super) fn title(&self, is_alone: bool, cx: &mut Context<Self>) -> Option<Div> {
        let record = self.store.thread(self.active?)?;
        let title = title_of(record);
        let folder = self.sidebar.read(cx).name_of_folder(&record.folder);
        let place = format!("{title} — {}", record.folder.display());
        let before = if is_alone {
            space::ITEM_X
        } else {
            space::GUTTER
        };
        let block = div()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .overflow_hidden()
            .ml(px(before))
            .mr(px(space::ITEM_X))
            .child(folder_label(&folder))
            .child(mark())
            .child(self.title_button(&title, place, cx));
        Some(block)
    }

    fn title_button(
        &self,
        title: &SharedString,
        told: String,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let p = palette();
        let is_open = self.head.menu.is_some();
        let place = self.head.place.clone();
        let told = tip_below(place.clone(), told);
        let place = canvas(move |bounds, _, _| place.set(Some(bounds)), |_, _, _, _| {})
            .absolute()
            .inset(px(-stroke::HAIRLINE));
        let caret = div()
            .flex_none()
            .opacity(if is_open { 1.0 } else { 0.0 })
            .group_hover(GROUP, |s| s.opacity(1.0))
            .child(icons::glyph(glyph::CARET_DOWN, CARET, p.icon, cx));
        let button = div()
            .id("title-actions")
            .group(GROUP)
            .key_context(KEY_CONTEXT)
            .occlude()
            .flex()
            .min_w_0()
            .items_center()
            .gap(px(CARET_GAP))
            .h(px(BUTTON_HEIGHT))
            .px(px(BUTTON_PAD))
            .rounded(px(radius::ROW));
        pressable(button, format!("Actions for \u{201C}{title}\u{201D}"))
            .aria_expanded(is_open)
            .when(is_open, |d| d.bg(p.control_active))
            .when(!is_open, |d| {
                d.hover(move |s| s.bg(p.control_hover)).tooltip(told)
            })
            .capture_any_mouse_down(cx.listener(Self::pressed_under_menu))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|shell, press: &MouseDownEvent, _, _| {
                    if press.click_count == 2 {
                        shell.head.wait = None;
                    }
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(|shell, _, window, cx| {
                    window.prevent_default();
                    shell.open_title_menu(window, cx);
                }),
            )
            .on_click(cx.listener(|shell, event: &ClickEvent, window, cx| {
                if matches!(event, ClickEvent::Keyboard(_)) {
                    shell.open_title_menu(window, cx);
                } else {
                    shell.title_clicked(event.click_count(), window, cx);
                }
            }))
            .on_action(cx.listener(|shell, _: &OpenTitleMenu, window, cx| {
                shell.open_title_menu(window, cx);
            }))
            .on_action(cx.listener(|shell, _: &RenameOpenThread, window, cx| {
                shell.rename_open(window, cx);
            }))
            .child(place)
            .child(heading(title))
            .child(caret)
    }

    fn title_clicked(&mut self, count: usize, window: &mut Window, cx: &mut Context<Self>) {
        match count {
            1 => {
                let asked = self.active;
                self.head.wait = Some(cx.spawn_in(window, async move |shell, cx| {
                    cx.background_executor().timer(DOUBLE_CLICK_WAIT).await;
                    let _ = shell.update_in(cx, |shell, window, cx| {
                        if shell.active == asked {
                            shell.open_title_menu(window, cx);
                        }
                    });
                }));
            }
            2 => self.rename_open(window, cx),
            _ => {}
        }
    }

    fn open_title_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.head.wait = None;
        let is_occupied = self.head.menu.is_some()
            || self.dialog.is_some()
            || self.sidebar.read(cx).is_occupied();
        let Some((thread, place)) = self.active.zip(self.head.place.get()) else {
            return;
        };
        if is_occupied {
            return;
        }
        let items = self
            .sidebar
            .update(cx, |sidebar, cx| sidebar.thread_items(thread, cx));
        if items.is_empty() {
            return;
        }
        let at = point(place.left(), place.bottom() + px(ANCHOR_GAP));
        let menu = cx.new(|cx| ContextMenu::new(at, items, window, cx));
        let closed = cx.subscribe(&menu, |shell, _, _: &DismissEvent, cx| {
            shell.head.menu = None;
            cx.notify();
        });
        self.head.menu = Some((menu, closed));
        cx.notify();
    }

    fn rename_open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.head.wait = None;
        if let Some(thread) = self.active.filter(|_| self.dialog.is_none()) {
            self.sidebar.update(cx, |sidebar, cx| {
                sidebar.ask_thread_name(thread, window, cx);
            });
        }
    }

    pub(super) fn leave_title(&mut self) {
        self.head.wait = None;
        self.head.menu = None;
    }

    pub(super) fn title_menu(&self) -> Option<Entity<ContextMenu>> {
        let (menu, _) = self.head.menu.as_ref()?;
        Some(menu.clone())
    }

    fn pressed_under_menu(
        &mut self,
        press: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let is_double = press.button == MouseButton::Left && press.click_count == 2;
        if let Some(menu) = self.title_menu().filter(|_| is_double) {
            cx.stop_propagation();
            menu.update(cx, |menu, cx| menu.dismiss(window, cx));
            self.rename_open(window, cx);
        }
    }
}
