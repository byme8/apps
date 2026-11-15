use gpui::Rgba;

use crate::theme::{self, hex};

// DEPRECATED: the dark set only; read `theme::series()` for the active mode.
pub const SERIES: [Rgba; 8] = [
    hex(0x7564F9),
    hex(0xB3F72F),
    hex(0x61A6F6),
    hex(0x46DFFF),
    hex(0xCE5A36),
    hex(0x73FBBE),
    hex(0xD4A0A0),
    hex(0xC6B705),
];

// DEPRECATED: the dark set only; read `theme::series().other` for the active mode.
pub const OTHER: Rgba = hex(0x857F96);

pub fn series(index: usize) -> Rgba {
    theme::series().color(index)
}
