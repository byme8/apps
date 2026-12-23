use std::ops::Range;

use gpui::{AnyElement, Bounds, TextLayout, canvas, fill, point, prelude::*, px};

use crate::markdown_select_rows::rects;
use crate::markdown_tones::code_backing_color;
use crate::theme::radius;

const OUTSET_X: f32 = 2.0;
const INSET_Y: f32 = 2.0;

pub(crate) fn code_backing(layout: &TextLayout, ranges: Vec<Range<usize>>) -> Option<AnyElement> {
    if ranges.is_empty() {
        return None;
    }
    let layout = layout.clone();
    let color = code_backing_color();
    let backing = canvas(
        |_, _, _| (),
        move |_, (), window, _| {
            let align = window.text_style().text_align;
            for text in ranges.iter().flat_map(|r| rects(&layout, align, r)) {
                let chip = Bounds::from_corners(
                    point(text.left() - px(OUTSET_X), text.top() + px(INSET_Y)),
                    point(text.right() + px(OUTSET_X), text.bottom() - px(INSET_Y)),
                );
                window.paint_quad(fill(chip, color).corner_radii(px(radius::MARK)));
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_0();
    Some(backing.into_any_element())
}
