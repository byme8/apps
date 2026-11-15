use gpui::{
    AnyElement, App, Context, DismissEvent, Entity, MouseButton, MouseDownEvent, Pixels, Point, SharedString,
    Subscription, Window, div, point, prelude::*, px,
};
use ui_kit_gpui::menu::{ContextMenu, MenuItem};
use ui_kit_gpui::theme::{palette, radius};

use crate::Showcase;
use crate::page::{block, caption, page};

const TRACKS: usize = 30;
const KEY_ANCHOR: (f32, f32) = (300.0, 230.0);

pub struct MenuDemo {
    pub open: Option<Entity<ContextMenu>>,
    log: SharedString,
    _dismissed: Option<Subscription>,
}

impl Default for MenuDemo {
    fn default() -> Self {
        Self {
            open: None,
            log: "Right-click the area, or press M.".into(),
            _dismissed: None,
        }
    }
}

fn items(cx: &mut Context<Showcase>) -> Vec<MenuItem> {
    let view = cx.entity().downgrade();
    let say = move |what: SharedString| {
        let view = view.clone();
        move |_: &mut Window, cx: &mut App| {
            let _ = view.update(cx, |this, cx| {
                this.menu.log = format!("Chose \"{what}\"").into();
                cx.notify();
            });
        }
    };
    let mut items = vec![
        MenuItem::action("Cut", true, say("Cut".into())).shortcut("Ctrl+X"),
        MenuItem::submenu(
            "Move to track",
            true,
            vec![
                MenuItem::action("Track 1", true, say("Track 1".into())),
                MenuItem::action("Track 2", true, say("Track 2".into())),
                MenuItem::submenu(
                    "New track",
                    true,
                    vec![
                        MenuItem::action("Mono", true, say("Mono".into())),
                        MenuItem::action("Stereo", true, say("Stereo".into())),
                    ],
                ),
            ],
        ),
        MenuItem::action("Copy", true, say("Copy".into())).shortcut("Ctrl+C"),
        MenuItem::action("Paste", false, say("Paste".into())).shortcut("Ctrl+V"),
        MenuItem::separator(),
        MenuItem::action("Snap to zero crossings", true, say("Snap".into())).checked(true),
        MenuItem::action("Show the waveform overview", true, say("Overview".into())).checked(false),
        MenuItem::action(
            "A label long enough to be cut off at the menu's label width limit, so it ends in an ellipsis",
            true,
            say("Long".into()),
        ),
        MenuItem::submenu("Export", false, Vec::new()),
        MenuItem::separator(),
    ];
    for i in 1..=TRACKS {
        let label: SharedString = format!("Solo track {i}").into();
        items.push(MenuItem::action(label.clone(), true, say(label)));
    }
    items.push(MenuItem::separator());
    items.push(MenuItem::action("Delete", true, say("Delete".into())).shortcut("Del"));
    items
}

fn open(this: &mut Showcase, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Showcase>) {
    let items = items(cx);
    let menu = cx.new(|cx| ContextMenu::new(at, items, window, cx));
    this.menu._dismissed = Some(cx.subscribe(&menu, |this: &mut Showcase, _, _: &DismissEvent, cx| {
        this.menu.open = None;
        cx.notify();
    }));
    this.menu.open = Some(menu);
    cx.notify();
}

pub fn open_by_key(this: &mut Showcase, window: &mut Window, cx: &mut Context<Showcase>) {
    open(this, point(px(KEY_ANCHOR.0), px(KEY_ANCHOR.1)), window, cx);
}

pub fn menu_page(view: &Showcase, cx: &mut Context<Showcase>) -> AnyElement {
    let p = palette();
    let target = div()
        .id("menu-target")
        .flex()
        .items_center()
        .justify_center()
        .w(px(360.0))
        .h(px(120.0))
        .rounded(px(radius::CARD))
        .border_1()
        .border_color(p.line_strong)
        .bg(p.canvas)
        .text_color(p.text_dim)
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(|this, e: &MouseDownEvent, window, cx| open(this, e.position, window, cx)),
        )
        .child("Right-click here, or press M");
    let menu = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(target)
        .child(caption(view.menu.log.clone()))
        .child(caption(
            "Shortcuts, check marks with the slot reserved for every row, a disabled row and submenu, a truncated label, \
             and more rows than fit, so the panel caps at the window height and scrolls.",
        ))
        .children(view.menu.open.clone());
    page("Menu", "A context menu opens at the pointer, or from the keyboard with its first row highlighted.")
        .child(block(
            "Context menu",
            Some("menu::ContextMenu; submenus open on hover or Right, Escape or an outside click closes"),
            menu,
        ))
        .into_any_element()
}
