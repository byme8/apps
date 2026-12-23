use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    Anchor, Bounds, Context, Div, Entity, Pixels, Render, SharedString, Stateful, Window, anchored,
    canvas, div, point, prelude::*, px,
};

use crate::theme::stroke;
use crate::tip_text::Tip;

pub const TIP_ABOVE_GAP: f32 = 4.0;
const WINDOW_MARGIN: f32 = 5.0;

struct Above {
    tip: Entity<Tip>,
    target: Bounds<Pixels>,
}

impl Render for Above {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child(
            anchored()
                .attach(self.target, Anchor::TopCenter)
                .anchor(Anchor::BottomCenter)
                .offset(point(px(0.0), px(-TIP_ABOVE_GAP)))
                .snap_to_window_with_margin(px(WINDOW_MARGIN))
                .child(self.tip.clone()),
        )
    }
}

pub fn tip_above(control: Stateful<Div>, text: impl Into<SharedString>) -> Stateful<Div> {
    let text = text.into();
    let bounds = Rc::new(Cell::new(Bounds::default()));
    let drawn = bounds.clone();
    let probe = canvas(move |at, _, _| drawn.set(at), |_, (), _, _| {})
        .absolute()
        .inset(px(-stroke::HAIRLINE));
    control.relative().child(probe).tooltip(move |_, cx| {
        let tip = cx.new(|cx| Tip::new(text.clone(), cx));
        let target = bounds.get();
        cx.new(|_| Above { tip, target }).into()
    })
}
