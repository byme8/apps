use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    Anchor, Bounds, Context, Div, Entity, Pixels, Render, SharedString, Stateful, Window, anchored,
    canvas, div, point, prelude::*, px,
};

use crate::theme::stroke;
use crate::tip_text::Tip;

pub const TIP_ABOVE_GAP: f32 = 4.0;
pub const TIP_LEFT_GAP: f32 = 12.0;
const WINDOW_MARGIN: f32 = 5.0;

#[derive(Clone, Copy)]
enum Side {
    Above,
    Left,
}

struct Placed {
    tip: Entity<Tip>,
    target: Bounds<Pixels>,
    side: Side,
}

impl Render for Placed {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (at, corner, x, y) = match self.side {
            Side::Above => (Anchor::TopCenter, Anchor::BottomCenter, 0.0, -TIP_ABOVE_GAP),
            Side::Left => (Anchor::LeftCenter, Anchor::RightCenter, -TIP_LEFT_GAP, 0.0),
        };
        div().child(
            anchored()
                .attach(self.target, at)
                .anchor(corner)
                .offset(point(px(x), px(y)))
                .snap_to_window_with_margin(px(WINDOW_MARGIN))
                .child(self.tip.clone()),
        )
    }
}

pub fn tip_above(control: Stateful<Div>, text: impl Into<SharedString>) -> Stateful<Div> {
    placed(control, text.into(), Side::Above)
}

pub fn tip_left(control: Stateful<Div>, text: impl Into<SharedString>) -> Stateful<Div> {
    placed(control, text.into(), Side::Left)
}

fn placed(control: Stateful<Div>, text: SharedString, side: Side) -> Stateful<Div> {
    let bounds = Rc::new(Cell::new(Bounds::default()));
    let drawn = bounds.clone();
    let probe = canvas(move |at, _, _| drawn.set(at), |_, (), _, _| {})
        .absolute()
        .inset(px(-stroke::HAIRLINE));
    control.relative().child(probe).tooltip(move |_, cx| {
        let tip = cx.new(|cx| Tip::new(text.clone(), cx));
        let target = bounds.get();
        cx.new(|_| Placed { tip, target, side }).into()
    })
}
