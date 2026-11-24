use crate::theme::{Mode, Palette, Theme, hex};

pub const DARK: Palette = Palette {
    canvas: hex(0x131119),
    panel: hex(0x1C1A26),
    raised: hex(0x282534),
    raised_hover: hex(0x343044),
    line: hex(0x2C293B),
    line_strong: hex(0x7668B8),
    select: hex(0x352F4D),
    text: hex(0xD8D5E3),
    text_dim: hex(0x9590A6),
    text_strong: hex(0xF5F3FA),
    accent: hex(0xFF9A2E),
    danger: hex(0xF2508A),
    danger_text: hex(0xFAB4CB),
    success: hex(0x63C788),
    icon: hex(0x7C7696),
    icon_dim: hex(0x6B6582),
    on_fill: hex(0x18161F),
};

pub const LIGHT: Palette = Palette {
    canvas: hex(0xFBFAFD),
    panel: hex(0xF2F0F7),
    raised: hex(0xE7E4EF),
    raised_hover: hex(0xDBD7E6),
    line: hex(0xDEDAE7),
    line_strong: hex(0x6E60B0),
    select: hex(0xDCD5F2),
    text: hex(0x2B2737),
    text_dim: hex(0x625C74),
    text_strong: hex(0x17141F),
    accent: hex(0xB65A00),
    danger: hex(0xC2185B),
    danger_text: hex(0xA3134B),
    success: hex(0x1E7543),
    icon: hex(0x6F6989),
    icon_dim: hex(0x827C9A),
    on_fill: hex(0xFFFFFF),
};

#[cfg(target_os = "macos")]
pub const BODY_PREFERENCE: &[&str] = &[".SystemUIFont"];
#[cfg(not(target_os = "macos"))]
pub const BODY_PREFERENCE: &[&str] = &["Bahnschrift", "Segoe UI"];

pub const THEME: Theme = Theme {
    dark: Mode::dark(DARK),
    light: Mode::light(LIGHT),
    body_preference: BODY_PREFERENCE,
};
