use std::time::Duration;

use gpui::{Div, ElementId, Stateful, prelude::*};

use crate::glyph;
use crate::widgets::{icon_button, labelled, tip};

pub const COPIED_FOR: Duration = Duration::from_millis(1500);

const COPIED: &str = "Copied";

pub fn copy_button(id: impl Into<ElementId>, what: &'static str, is_copied: bool) -> Stateful<Div> {
    let (mark, said) = if is_copied {
        (glyph::CHECK, COPIED)
    } else {
        (glyph::COPY, what)
    };
    labelled(icon_button(id, mark, None, true), said).tooltip(tip(said))
}
