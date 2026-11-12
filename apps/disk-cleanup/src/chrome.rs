use gpui::{
    Anchor, AnyElement, BorderStyle, Bounds, ClickEvent, Context, MouseButton, PathBuilder, Pixels,
    Point, Rgba, Role, SharedString, Window, WindowControlArea, canvas, deferred, div, point,
    prelude::*, px, quad, size,
};

use crate::app::{Action, DiskView};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::widgets::{self, labelled, labelled_as, tip};
use crate::ops::format_size;
use crate::theme::{self, layout, radius, space, text};

const MAC: bool = cfg!(target_os = "macos");
const MAC_TRAFFIC_LIGHTS: f32 = 78.0;

#[derive(Default)]
pub struct ChromeUi {
    scan_menu: bool,
    menu_closed_at: Option<Point<Pixels>>,
    should_move: bool,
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
    let maximized = window.is_maximized();
    let inset = if MAC { MAC_TRAFFIC_LIGHTS } else { layout::TITLE_INSET };
    let content = div()
        .flex()
        .flex_1()
        .min_w_0()
        .items_center()
        .gap(px(space::ITEM_X))
        .h(px(space::CONTROL_HEIGHT))
        .ml(px(inset))
        .mr(px(if MAC { layout::TITLE_INSET } else { 10.0 }));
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
    let bar = div()
        .id("title-bar")
        .flex()
        .flex_none()
        .items_center()
        .h(px(layout::TITLE_HEIGHT))
        .bg(theme::PANEL)
        .window_control_area(WindowControlArea::Drag)
        .when(!cfg!(windows), |d| {
            d.on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.chrome.should_move = true),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.chrome.should_move = false),
            )
            .on_mouse_down_out(cx.listener(|this, _, _, _| this.chrome.should_move = false))
            .on_mouse_move(cx.listener(|this, _, window, _| {
                if std::mem::take(&mut this.chrome.should_move) {
                    window.start_window_move();
                }
            }))
            .on_click(|e, window, _| {
                if e.click_count() == 2 {
                    if MAC {
                        window.titlebar_double_click();
                    } else {
                        window.zoom_window();
                    }
                }
            })
        })
        .child(content);
    let bar = if MAC {
        bar
    } else {
        bar.child(
            div()
                .flex()
                .flex_none()
                .h_full()
                .child(window_button(Control::Minimize, maximized))
                .child(window_button(Control::Maximize, maximized))
                .child(window_button(Control::Close, maximized))
                .inspect_as("window buttons"),
        )
    };
    bar.inspect_as("title bar").into_any_element()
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

#[derive(Clone, Copy, PartialEq)]
enum Control {
    Minimize,
    Maximize,
    Close,
}

fn window_button(control: Control, maximized: bool) -> impl IntoElement {
    let (id, name, area) = match control {
        Control::Minimize => ("window-minimize", "Minimize", WindowControlArea::Min),
        Control::Maximize if maximized => ("window-maximize", "Restore", WindowControlArea::Max),
        Control::Maximize => ("window-maximize", "Maximize", WindowControlArea::Max),
        Control::Close => ("window-close", "Close", WindowControlArea::Close),
    };
    let hover_fill = if control == Control::Close {
        theme::REMOVE
    } else {
        theme::RAISED_HOVER
    };
    let button = div()
        .id(id)
        .flex_none()
        .w(px(layout::WINDOW_BUTTON_WIDTH))
        .h_full()
        .occlude()
        .hover(move |st| st.bg(hover_fill))
        .window_control_area(area)
        .tooltip(tip(name))
        .when(!cfg!(windows), |d| {
            d.on_click(move |_, window, _| match control {
                Control::Minimize => window.minimize_window(),
                Control::Maximize => window.zoom_window(),
                Control::Close => window.remove_window(),
            })
        })
        .child(
            canvas(|_, _, _| (), move |bounds, (), window, _| {
                let hovered = bounds.contains(&window.mouse_position());
                let ink = match (hovered, control) {
                    (false, _) => theme::TEXT_DIM,
                    (true, Control::Close) => theme::CANVAS,
                    (true, _) => theme::TEXT_STRONG,
                };
                paint_glyph(window, bounds.center(), control, maximized, ink);
            })
            .size_full(),
        );
    labelled(button, name)
}

fn paint_glyph(window: &mut Window, c: Point<Pixels>, control: Control, maximized: bool, ink: Rgba) {
    let stroke = |window: &mut Window, points: &[(f32, f32)]| {
        let mut path = PathBuilder::stroke(px(1.2));
        for (i, &(x, y)) in points.iter().enumerate() {
            let at = point(c.x + px(x), c.y + px(y));
            if i == 0 {
                path.move_to(at);
            } else {
                path.line_to(at);
            }
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, ink);
        }
    };
    let square = |window: &mut Window, dx: f32, dy: f32, side: f32, fill: Rgba| {
        let bounds = Bounds::new(
            point(c.x + px(dx - side / 2.0), c.y + px(dy - side / 2.0)),
            size(px(side), px(side)),
        );
        window.paint_quad(quad(bounds, px(1.0), fill, px(1.2), ink, BorderStyle::default()));
    };
    match control {
        Control::Minimize => stroke(window, &[(-5.0, 0.0), (5.0, 0.0)]),
        Control::Maximize if maximized => {
            square(window, 1.5, -1.5, 8.0, theme::tint(theme::PANEL, 0.0));
            square(window, -1.0, 1.0, 8.0, theme::PANEL);
        }
        Control::Maximize => square(window, 0.0, 0.0, 10.0, theme::tint(theme::PANEL, 0.0)),
        Control::Close => {
            stroke(window, &[(-5.0, -5.0), (5.0, 5.0)]);
            stroke(window, &[(-5.0, 5.0), (5.0, -5.0)]);
        }
    }
}

pub fn window_edges(_view: &mut DiskView, window: &mut Window, _cx: &mut Context<DiskView>) -> AnyElement {
    if window.is_maximized() {
        return div().into_any_element();
    }
    let outline = div()
        .absolute()
        .inset_0()
        .border_1()
        .border_color(theme::tint(theme::LINE_STRONG, theme::WINDOW_OUTLINE));
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    let outline = if matches!(window.window_decorations(), gpui::Decorations::Client { .. }) {
        outline.children(linux_grips())
    } else {
        outline
    };
    outline.into_any_element()
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn linux_grips() -> Vec<AnyElement> {
    use gpui::ResizeEdge as E;
    let g = px(layout::GRIP);
    let edges = [
        E::Top,
        E::Bottom,
        E::Left,
        E::Right,
        E::TopLeft,
        E::TopRight,
        E::BottomLeft,
        E::BottomRight,
    ];
    edges
        .into_iter()
        .enumerate()
        .map(|(i, edge)| {
            let d = div().id(("resize-grip", i)).absolute().occlude();
            let d = match edge {
                E::Top => d.top_0().left(g).right(g).h(g).cursor_ns_resize(),
                E::Bottom => d.bottom_0().left(g).right(g).h(g).cursor_ns_resize(),
                E::Left => d.left_0().top(g).bottom(g).w(g).cursor_ew_resize(),
                E::Right => d.right_0().top(g).bottom(g).w(g).cursor_ew_resize(),
                E::TopLeft => d.top_0().left_0().size(g).cursor_nwse_resize(),
                E::BottomRight => d.bottom_0().right_0().size(g).cursor_nwse_resize(),
                E::TopRight => d.top_0().right_0().size(g).cursor_nesw_resize(),
                E::BottomLeft => d.bottom_0().left_0().size(g).cursor_nesw_resize(),
            };
            d.on_mouse_down(MouseButton::Left, move |_, window, _| {
                window.start_window_resize(edge)
            })
            .into_any_element()
        })
        .collect()
}
