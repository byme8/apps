use gpui::Rgba;

use crate::theme::hex;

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

pub const OTHER: Rgba = hex(0x857F96);

pub fn series(index: usize) -> Rgba {
    SERIES[index % SERIES.len()]
}
