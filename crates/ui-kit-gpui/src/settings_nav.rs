use std::rc::Rc;

use gpui::{
    AnyElement, App, Div, ElementId, FocusHandle, KeyDownEvent, Role, Stateful, Window, div,
    prelude::*, px,
};

use crate::focus::app_owned;
use crate::inspect::InspectExt;
use crate::settings_page::{Frame, PAGE_NAME, scrolled_page, shell};
use crate::table::{Disclosure, RowMark, TreeRow, tree_row_marked};
use crate::theme::{palette, space};

pub const NAV_WIDTH: f32 = 208.0;

pub type OnNav = Rc<dyn Fn(&'static str, &mut Window, &mut App)>;

pub struct NavList<'a> {
    pub items: &'a [(&'static str, &'static str)],
    pub selected: &'static str,
    pub focus: &'a FocusHandle,
    pub on_select: OnNav,
}

impl NavList<'_> {
    fn label(&self) -> &'static str {
        self.items
            .iter()
            .find(|(id, _)| *id == self.selected)
            .map_or("", |(_, label)| label)
    }

    fn neighbour(&self, forward: bool) -> Option<&'static str> {
        let at = self.items.iter().position(|(id, _)| *id == self.selected)?;
        let next = if forward { at + 1 } else { at.checked_sub(1)? };
        self.items.get(next).map(|(id, _)| *id)
    }
}

pub fn frame_with_nav(
    window: &Window,
    f: Frame,
    nav: NavList,
    page: impl IntoElement,
    overlays: Vec<AnyElement>,
    cx: &App,
) -> Stateful<Div> {
    let label = nav.label();
    let trail: &[&str] = if label.is_empty() {
        &[PAGE_NAME]
    } else {
        &[PAGE_NAME, label]
    };
    let body = div()
        .flex()
        .size_full()
        .child(nav_list(&nav, window))
        .child(scrolled_page(f.scroll, page));
    shell(window, &f, trail, body, overlays, cx)
}

fn nav_list(nav: &NavList, window: &Window) -> impl IntoElement {
    let p = palette();
    let focused = nav.focus.is_focused(window);
    let rows = nav.items.iter().map(|&(id, label)| {
        let selected = id == nav.selected;
        let mark = match (selected, focused) {
            (false, _) => RowMark::Plain,
            (true, true) => RowMark::Focused,
            (true, false) => RowMark::Selected,
        };
        let row = TreeRow {
            name: label.into(),
            depth: 0,
            disclosure: Disclosure::Leaf,
            cells: Vec::new(),
            selected,
            tooltip: label.into(),
            name_min_width: 0.0,
        };
        let chosen = nav.on_select.clone();
        let row_id = ElementId::Name(format!("settings-nav-{id}").into());
        tree_row_marked(row_id, row, mark, p.text, |_, _| {})
            .on_click(move |_, window, cx| chosen(id, window, cx))
    });
    let down = nav.neighbour(true);
    let up = nav.neighbour(false);
    let on_select = nav.on_select.clone();
    app_owned(div().id("settings-nav"), nav.focus)
        .tab_index(0)
        .role(Role::Tree)
        .aria_label(PAGE_NAME)
        .on_key_down(move |e: &KeyDownEvent, window, cx| {
            let m = &e.keystroke.modifiers;
            if m.control || m.alt || m.shift || m.platform {
                return;
            }
            let to = match e.keystroke.key.as_str() {
                "down" => down,
                "up" => up,
                _ => return,
            };
            cx.stop_propagation();
            if let Some(id) = to {
                on_select(id, window, cx);
            }
        })
        .flex_none()
        .w(px(NAV_WIDTH))
        .h_full()
        .flex()
        .flex_col()
        .py(px(space::ITEM_Y))
        .bg(p.sidebar)
        .border_r_1()
        .border_color(p.line)
        .children(rows)
        .inspect_as("navigation")
}
