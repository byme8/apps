use crate::theme::{Mode, Palette, Theme, hex, hex_alpha};

pub const DARK: Palette = Palette {
    canvas: hex(0x000000),
    panel: hex(0x111111),
    raised: hex(0x1A1A1A),
    raised_hover: hex(0x222222),
    line: hex(0x242424),
    line_strong: hex(0x737373),
    select: hex(0x282828),
    text: hex(0xE5E5E5),
    text_dim: hex(0xA3A3A3),
    text_strong: hex(0xFAFAFA),
    accent: hex(0x346BF1),
    danger: hex(0xE7000B),
    danger_text: hex(0xFF6467),
    success: hex(0x00D492),
    icon: hex(0x8F8F8F),
    icon_dim: hex(0x737373),
    on_fill: hex(0xFFFFFF),
    control: hex_alpha(0xFFFFFF, 0.035),
    control_hover: hex_alpha(0xFFFFFF, 0.07),
    control_line: hex_alpha(0xFFFFFF, 0.11),
};

pub const LIGHT: Palette = Palette {
    canvas: hex(0xFCFCFC),
    panel: hex(0xF4F4F5),
    raised: hex(0xE8E8EB),
    raised_hover: hex(0xDCDCE0),
    line: hex(0xE4E4E7),
    line_strong: hex(0x71717B),
    select: hex(0xD4D4D8),
    text: hex(0x27272A),
    text_dim: hex(0x52525C),
    text_strong: hex(0x09090B),
    accent: hex(0x1B4ED8),
    danger: hex(0xC10007),
    danger_text: hex(0x9F0712),
    success: hex(0x007A55),
    icon: hex(0x71717B),
    icon_dim: hex(0x8B8B95),
    on_fill: hex(0xFFFFFF),
    control: hex(0xFFFFFF),
    control_hover: hex(0xFAFAFA),
    control_line: hex(0xD4D4D8),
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
