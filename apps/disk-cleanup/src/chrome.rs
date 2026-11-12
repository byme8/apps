use gpui::{
    Anchor, AnyElement, ClickEvent, Context, Pixels, Point, Role, SharedString, Window, deferred,
    div, point, prelude::*, px,
};

use crate::app::{Action, DiskView};
use ui_kit_gpui::chrome::{self as kit, TitleBarState};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::widgets::{self, labelled, labelled_as, tip};
use crate::ops::format_size;
use crate::theme::{self, radius, space, text};

#[derive(Default)]
pub struct ChromeUi {
    scan_menu: bool,
    menu_closed_at: Option<Point<Pixels>>,
    title_bar: TitleBarState,
}

fn open_menu(view: &mut DiskView) {
    view.chrome.scan_menu = true;
    view.close_popup = Some(|v: &mut DiskView| v.chrome.scan_menu = false);
}

fn close_menu(view: &mut DiskView) {
    if view.chrome.scan_menu {
        view.chrome.scan_menu = false;
        view.close_popup = None;
    }
}

pub fn title_bar(view: &mut DiskView, window: &mut Window, cx: &mut Context<DiskView>) -> AnyElement {
    let content = kit::title_content();
    let content = if view.state.tree.is_some() {
        let path = path(view, cx).inspect_as("path");
        content
            .child(path)
            .child(actions(view, cx).inspect_as("title actions"))
    } else {
        content.child(
            div()
                .font_weight(theme::STRONG)
                .text_size(px(text::BODY))
                .text_color(theme::TEXT_STRONG)
                .child("Disk Cleanup")
                .inspect_as("app name"),
        )
    };
    kit::title_bar(content, &view.chrome.title_bar, window).into_any_element()
}

fn path(view: &DiskView, cx: &mut Context<DiskView>) -> AnyElement {
    let s = &view.state;
    let tree = s.tree.as_ref().expect("path needs a tree");
    let target = s.target();
    let mut row = div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .overflow_hidden()
        .whitespace_nowrap()
        .text_size(px(text::BODY));
    for (i, id) in tree.ancestry(target).into_iter().enumerate() {
        if i > 0 {
            row = row.child(div().flex_none().text_color(theme::LINE_STRONG).child("\\"));
        }
        let name = if i == 0 {
            let root = tree.root_path.display().to_string();
            root.trim_end_matches('\\').to_owned()
        } else {
            tree.get(id).name.clone()
        };
        let (color, weight) = if id == s.view_root {
            (theme::TEXT_STRONG, theme::STRONG)
        } else if id == target {
            (theme::TEXT, theme::REGULAR)
        } else {
            (theme::TEXT_DIM, theme::REGULAR)
        };
        let segment = div()
            .id(("path-segment", i))
            .flex_none()
            .py(px(5.0))
            .cursor_pointer()
            .occlude()
            .text_color(color)
            .font_weight(weight)
            .hover(|st| st.text_color(theme::TEXT_STRONG))
            .tooltip(tip("Show this folder"))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.dispatch(Action::GoTo(id), cx)
            }))
            .child(name.clone());
        row = row.child(labelled(segment, name));
    }
    row.into_any_element()
}

fn actions(view: &mut DiskView, cx: &mut Context<DiskView>) -> AnyElement {
    let enabled = !view.state.busy();
    if !enabled || view.state.pending_delete.is_some() {
        close_menu(view);
    }
    let menu_open = view.chrome.scan_menu;
    let mut rescan = widgets::button("rescan-all", "Rescan", enabled)
        .occlude()
        .tooltip(tip("Scan the whole tree again"));
    if enabled {
        rescan = rescan.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.dispatch(Action::RescanAll, cx)
        }));
    }
    let mut another = widgets::button("scan-another", "Scan another…", enabled)
        .occlude()
        .aria_expanded(menu_open);
    if enabled {
        another = another.on_click(cx.listener(|this, e: &ClickEvent, _, cx| {
            let down = match e {
                ClickEvent::Mouse(m) => Some(m.down.position),
                _ => None,
            };
            let just_closed = down.is_some() && this.chrome.menu_closed_at.take() == down;
            if this.chrome.scan_menu {
                close_menu(this);
            } else if !just_closed {
                open_menu(this);
            }
            cx.notify();
        }));
    }
    let mut anchor = div()
        .relative()
        .flex_none()
        .child(labelled(another, "Scan another…"));
    if menu_open {
        anchor = anchor.child(
            div().absolute().right_0().top_full().size_0().child(deferred(
                gpui::anchored()
                    .anchor(Anchor::TopRight)
                    .offset(point(px(0.0), px(4.0)))
                    .child(scan_menu(view, cx)),
            )),
        );
    }
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(space::ITEM_X))
        .child(labelled(rescan, "Rescan"))
        .child(anchor)
        .into_any_element()
}

fn scan_menu(view: &DiskView, cx: &mut Context<DiskView>) -> impl IntoElement {
    let item = |id: SharedString, label: String, detail: Option<String>| {
        let row = div()
            .id(id)
            .flex()
            .items_center()
            .justify_between()
            .gap(px(24.0))
            .h(px(space::CONTROL_HEIGHT))
            .px(px(space::BUTTON_PAD_X))
            .rounded(px(radius::BUTTON))
            .cursor_pointer()
            .text_color(theme::TEXT)
            .hover(|st| st.bg(theme::RAISED_HOVER).text_color(theme::TEXT_STRONG))
            .child(label.clone())
            .when_some(detail, |d, detail| {
                d.child(div().text_color(theme::TEXT_DIM).child(detail))
            });
        labelled_as(row, Role::MenuItem, label)
    };
    let menu = div()
        .id("scan-menu")
        .occlude()
        .flex()
        .flex_col()
        .min_w(px(200.0))
        .p(px(space::MENU_MARGIN))
        .bg(theme::PANEL)
        .border_1()
        .border_color(theme::LINE)
        .rounded(px(radius::MENU))
        .font_family(theme::fonts(cx).body.clone())
        .text_size(px(text::BODY))
        .whitespace_nowrap()
        .on_mouse_down_out(cx.listener(|this, e: &gpui::MouseDownEvent, _, cx| {
            this.chrome.menu_closed_at = Some(e.position);
            close_menu(this);
            cx.notify();
        }));
    let mut menu = labelled_as(menu, Role::Menu, "Scan another…");
    for (i, drive) in view.state.drives.iter().enumerate() {
        let mount = drive.mount.clone();
        let free = format!("{} free", format_size(drive.available));
        menu = menu.child(
            item(format!("scan-drive-{i}").into(), drive.mount.display().to_string(), Some(free))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    close_menu(this);
                    this.scan(mount.clone(), cx);
                })),
        );
    }
    menu.child(div().h(px(1.0)).my(px(3.0)).bg(theme::LINE)).child(
        item("scan-folder".into(), "Choose a folder…".to_owned(), None).on_click(cx.listener(
            |this, _: &ClickEvent, _, cx| {
                close_menu(this);
                cx.notify();
                this.pick_folder(cx);
            },
        )),
    )
    .inspect_as("scan menu")
    .layer()
}

