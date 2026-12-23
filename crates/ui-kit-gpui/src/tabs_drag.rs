use std::any::Any;
use std::rc::Rc;

use gpui::{App, Context, Div, ElementId, SharedString, Stateful, Window, div, prelude::*, px};

use crate::elevation;
use crate::menu;
use crate::tabs::{TAB_HEIGHT, TAB_MAX_WIDTH, TAB_PAD_LEFT};
use crate::theme::{self, palette, radius, text};

pub const TAB_INSERT_BAR: f32 = 2.0;

pub(crate) type OnReorder = Rc<dyn Fn(usize, usize, &mut Window, &mut App)>;

#[derive(Clone)]
pub(crate) struct DraggedTab {
    strip: ElementId,
    from: usize,
    title: SharedString,
}

#[derive(Clone)]
pub(crate) struct Target {
    pub strip: ElementId,
    pub reorder: OnReorder,
}

#[derive(Clone, Copy)]
enum Side {
    Left,
    Right,
}

fn landing(v: &dyn Any, strip: &ElementId, to: usize, tail: bool) -> Option<Side> {
    let d = v.downcast_ref::<DraggedTab>()?;
    if &d.strip != strip || d.from == to {
        return None;
    }
    Some(if d.from < to && !tail {
        Side::Right
    } else {
        Side::Left
    })
}

struct Preview {
    title: SharedString,
}

impl Render for Preview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = palette();
        div()
            .flex()
            .items_center()
            .h(px(TAB_HEIGHT))
            .max_w(px(TAB_MAX_WIDTH))
            .px(px(TAB_PAD_LEFT))
            .rounded(px(radius::ROW))
            .bg(p.popover)
            .border_1()
            .border_color(menu::edge())
            .shadow(elevation::menu())
            .font_family(theme::fonts(cx).body.clone())
            .font_weight(theme::MEDIUM)
            .text_size(px(text::SMALL))
            .line_height(px(text::LINE_SMALL))
            .text_color(p.text_strong)
            .whitespace_nowrap()
            .child(div().min_w_0().truncate().child(self.title.clone()))
    }
}

impl Target {
    pub fn source(&self, el: Stateful<Div>, from: usize, title: SharedString) -> Stateful<Div> {
        let value = DraggedTab {
            strip: self.strip.clone(),
            from,
            title,
        };
        el.on_drag(value, |d, _, _, cx| {
            cx.new(|_| Preview {
                title: d.title.clone(),
            })
        })
    }

    pub fn drop_zone(&self, el: Stateful<Div>, to: usize, tail: bool) -> Stateful<Div> {
        let accent = palette().accent;
        let (strip, reorder) = (self.strip.clone(), self.reorder.clone());
        let strip_bar = strip.clone();
        let overlay = div()
            .id("drop-bar")
            .absolute()
            .inset_0()
            .drag_over::<DraggedTab>(move |s, d, _, _| match landing(d, &strip_bar, to, tail) {
                Some(Side::Left) => s.border_l(px(TAB_INSERT_BAR)).border_color(accent),
                Some(Side::Right) => s.border_r(px(TAB_INSERT_BAR)).border_color(accent),
                None => s,
            });
        el.relative()
            .can_drop(move |v, _, _| landing(v, &strip, to, tail).is_some())
            .on_drop(move |d: &DraggedTab, window, cx| reorder(d.from, to, window, cx))
            .child(overlay)
    }
}
