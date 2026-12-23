use gpui::{Div, ElementId, Pixels, Point, Stateful, point, prelude::*, px};

use crate::chrome::{TITLE_INSET, TitleBarState, has_traffic_lights, top_row};

pub const TALL_TITLE: f32 = 52.0;
const LIGHT_HEIGHT: f32 = 14.0;

pub fn tall_row(id: impl Into<ElementId>, state: &TitleBarState) -> Stateful<Div> {
    top_row(id, state).h(px(TALL_TITLE))
}

pub fn tall_lights() -> Option<Point<Pixels>> {
    has_traffic_lights().then(|| point(px(TITLE_INSET), px((TALL_TITLE - LIGHT_HEIGHT) / 2.0)))
}
