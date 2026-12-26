use std::any::Any;
use std::rc::Rc;

use gpui::{App, Div, ElementId, SharedString, Stateful, Window, div, prelude::*, px};

use crate::drag::DragPreview;
use crate::theme::palette;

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

impl Target {
    pub fn source(&self, el: Stateful<Div>, from: usize, title: SharedString) -> Stateful<Div> {
        let value = DraggedTab {
            strip: self.strip.clone(),
            from,
            title,
        };
        el.on_drag(value, |d, _, _, cx| {
            cx.new(|_| DragPreview::new(d.title.clone()))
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
