use gpui::{Div, Stateful, prelude::*, px};

use crate::elevation;
use crate::text_field::{LINE_HEIGHT, MULTILINE_PAD_Y, TextField};
use crate::theme::{palette, radius, space, text};

pub const READING_LINE: f32 = text::LINE_READING;
const READING_PAD_Y: f32 = (space::CONTROL_HEIGHT - READING_LINE) / 2.0 - 1.0;

#[derive(Clone, Copy, Default)]
pub(crate) struct Look {
    bare: bool,
    reading: bool,
}

impl Look {
    fn letters(self) -> (f32, f32, f32) {
        if self.reading {
            (text::READING, READING_LINE, READING_PAD_Y)
        } else {
            (text::CONTROL, LINE_HEIGHT, MULTILINE_PAD_Y)
        }
    }

    pub(crate) fn dress(
        self,
        field: Stateful<Div>,
        multiline: bool,
        focused: bool,
    ) -> Stateful<Div> {
        let p = palette();
        let (size, line, pad_y) = self.letters();
        let field = match (multiline, self.bare) {
            (false, _) => field.items_center().h(px(space::CONTROL_HEIGHT)),
            (true, true) => field.relative(),
            (true, false) => field.relative().py(px(pad_y)),
        };
        field
            .when(!self.bare, |f| {
                f.px(px(space::CONTROL_PAD_X))
                    .rounded(px(radius::FIELD))
                    .border_1()
                    .border_color(if focused { p.primary } else { p.control_line })
                    .bg(p.control)
                    .shadow(if focused {
                        elevation::focus_glow()
                    } else {
                        elevation::control()
                    })
            })
            .text_size(px(size))
            .line_height(px(line))
            .text_color(p.text)
    }
}

impl TextField {
    pub fn bare(mut self) -> Self {
        self.look.bare = true;
        self
    }

    pub fn reading(mut self) -> Self {
        self.look.reading = true;
        self
    }
}
