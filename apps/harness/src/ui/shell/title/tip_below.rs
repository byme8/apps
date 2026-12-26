use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    Anchor, AnyView, App, Bounds, Context, Pixels, Render, SharedString, Window, anchored, div,
    point, prelude::*, px,
};
use ui_kit_gpui::widgets::{TIP_ABOVE_GAP, tip};

const WINDOW_MARGIN: f32 = 5.0;

struct Below {
    tip: AnyView,
    target: Bounds<Pixels>,
}

impl Render for Below {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child(
            anchored()
                .attach(self.target, Anchor::BottomCenter)
                .anchor(Anchor::TopCenter)
                .offset(point(px(0.0), px(TIP_ABOVE_GAP)))
                .snap_to_window_with_margin(px(WINDOW_MARGIN))
                .child(self.tip.clone()),
        )
    }
}

pub(super) fn tip_below(
    place: Rc<Cell<Option<Bounds<Pixels>>>>,
    text: impl Into<SharedString>,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let tip = tip(text);
    move |window, cx| {
        let tip = tip(window, cx);
        let target = place.get().unwrap_or_default();
        cx.new(|_| Below { tip, target }).into()
    }
}
