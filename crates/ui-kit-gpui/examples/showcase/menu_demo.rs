use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Context, DismissEvent, Entity, MouseButton, MouseDownEvent, Pixels,
    Point, SharedString, Subscription, Window, canvas, div, point, prelude::*, px,
};
use ui_kit_gpui::menu::{ContextMenu, MenuItem};
use ui_kit_gpui::theme::{palette, radius};
use ui_kit_gpui::widgets::button;

use crate::Showcase;
use crate::page::{block, caption, page};

const TRACKS: usize = 30;
const KEY_ANCHOR: (f32, f32) = (300.0, 230.0);
const SHORT: usize = 8;

pub struct MenuDemo {
    pub open: Option<Entity<ContextMenu>>,
    log: SharedString,
    _dismissed: Option<Subscription>,
    button: Rc<Cell<Bounds<Pixels>>>,
}

impl Default for MenuDemo {
    fn default() -> Self {
        Self {
            open: None,
            log: "Right-click the area, or press M.".into(),
            _dismissed: None,
            button: Rc::default(),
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
        MenuItem::action("Paste", false, say("Paste".into()))
            .shortcut("Ctrl+V")
            .tooltip("The clipboard is empty"),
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

enum Where {
    At(Point<Pixels>),
    Below(Bounds<Pixels>),
}

fn open(this: &mut Showcase, place: Where, window: &mut Window, cx: &mut Context<Showcase>) {
    let items = match place {
        Where::At(_) => items(cx),
        Where::Below(_) => items(cx).into_iter().take(SHORT).collect(),
    };
    let menu = cx.new(|cx| match place {
        Where::At(at) => ContextMenu::new(at, items, window, cx),
        Where::Below(button) => ContextMenu::anchored_to(button, items, window, cx),
    });
    this.menu._dismissed = Some(cx.subscribe(
        &menu,
        |this: &mut Showcase, _, _: &DismissEvent, cx| {
            this.menu.open = None;
            cx.notify();
        },
    ));
    this.menu.open = Some(menu);
    cx.notify();
}

pub fn open_by_key(this: &mut Showcase, window: &mut Window, cx: &mut Context<Showcase>) {
    open(
        this,
        Where::At(point(px(KEY_ANCHOR.0), px(KEY_ANCHOR.1))),
        window,
        cx,
    );
}

pub fn open_below_button(this: &mut Showcase, window: &mut Window, cx: &mut Context<Showcase>) {
    let at = this.menu.button.get();
    open(this, Where::Below(at), window, cx);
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
            cx.listener(|this, e: &MouseDownEvent, window, cx| {
                open(this, Where::At(e.position), window, cx)
            }),
        )
        .child("Right-click here, or press M");
    let menu = div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(target)
        .child(caption(view.menu.log.clone()))
        .child(caption(
            "Shortcuts, check marks with the slot reserved for every row, a disabled row that says why in its tooltip, a disabled submenu, a truncated label, \
             and more rows than fit, so the panel caps at the window height and scrolls.",
        ))
        .children(view.menu.open.clone());
    let slot = view.menu.button.clone();
    let anchored = div()
        .flex()
        .flex_col()
        .items_end()
        .gap(px(10.0))
        .w(px(360.0))
        .child(
            button("menu-anchor", "Pull…", true)
                .relative()
                .child(
                    canvas(move |b, _, _| slot.set(b), |_, _, _, _| {})
                        .absolute()
                        .size_full(),
                )
                .on_click(cx.listener(|this, _, window, cx| open_below_button(this, window, cx))),
        )
        .child(caption(
            "Click the button, or press B: the menu opens 2 below it, right edges matched.",
        ));
    page(
        "Menu",
        "A context menu opens at the pointer, or from the keyboard with its first row highlighted.",
    )
    .child(block(
        "Context menu",
        Some(
            "menu::ContextMenu; submenus open on hover or Right, Escape or an outside click closes",
        ),
        menu,
    ))
    .child(block(
        "Anchored to a button",
        Some("menu::ContextMenu::anchored_to; flips above, or moves inward, when there is no room"),
        anchored,
    ))
    .into_any_element()
}
