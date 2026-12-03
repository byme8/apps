use gpui::{Background, Rgba, linear_color_stop, linear_gradient};

use crate::theme::{self, Mode, ModeKind, Palette, Theme, hex, hex_alpha};

pub const DARK: Palette = Palette {
    canvas: hex(0x131215),
    panel: hex(0x171519),
    raised: hex(0x252428),
    raised_hover: hex(0x312F33),
    line: hex(0x3F3E42),
    line_strong: hex(0x949297),
    select: hex_alpha(0xB6AAD9, 0.25),
    text: hex(0xE7E1F8),
    text_dim: hex(0x9687C0),
    text_strong: hex(0xF2F0F8),
    accent: hex(0xB89CFF),
    danger: hex(0xFF8998),
    danger_text: hex(0xFFB6BF),
    success: hex(0x90E3C6),
    icon: hex(0xE7E1F8),
    icon_dim: hex(0x9687C0),
    on_fill: hex(0x252428),
    control: hex(0x252428),
    control_hover: hex(0x54477A),
    control_active: hex(0x6E5F97),
    control_line: hex(0x949297),
};

pub const LIGHT: Palette = Palette {
    canvas: hex(0xF7F6FB),
    panel: hex(0xEFEDF2),
    raised: hex(0xFFFFFF),
    raised_hover: hex(0xE3E2E7),
    line: hex(0xD6D5DA),
    line_strong: hex(0x817F84),
    select: hex_alpha(0x75669F, 0.25),
    text: hex(0x3E315F),
    text_dim: hex(0x584A7D),
    text_strong: hex(0x180E30),
    accent: hex(0x764EDD),
    danger: hex(0xC52D4F),
    danger_text: hex(0xB12947),
    success: hex(0x008865),
    icon: hex(0x75669F),
    icon_dim: hex(0x9687C0),
    on_fill: hex(0xFFFFFF),
    control: hex(0xFFFFFF),
    control_hover: hex(0xD2C8EC),
    control_active: hex(0xB6AAD9),
    control_line: hex(0x817F84),
};

const GLOW_ANGLE: f32 = 96.0;
const GLOW_ALPHA: f32 = 0.5;
const GLOW_LEADING_STOP: f32 = 0.3984;

pub fn glow() -> Background {
    let (leading, trailing) = match theme::mode() {
        ModeKind::Dark => (hex(0x3E315F), hex(0x701C07)),
        ModeKind::Light => (hex(0xEADDFF), hex(0xFFDBC5)),
    };
    linear_gradient(
        GLOW_ANGLE,
        linear_color_stop(theme::tint(leading, GLOW_ALPHA), GLOW_LEADING_STOP),
        linear_color_stop(theme::tint(trailing, GLOW_ALPHA), 1.0),
    )
}

pub fn glow_field() -> Rgba {
    match theme::mode() {
        ModeKind::Dark => hex_alpha(0x000000, 0.2),
        ModeKind::Light => hex_alpha(0xFFFFFF, 0.4),
    }
}

#[cfg(target_os = "macos")]
pub const BODY_PREFERENCE: &[&str] = &[".SystemUIFont"];
#[cfg(not(target_os = "macos"))]
pub const BODY_PREFERENCE: &[&str] = &["Bahnschrift", "Segoe UI"];

pub const THEME: Theme = Theme {
    dark: Mode::dark(DARK),
    light: Mode::light(LIGHT),
    body_preference: BODY_PREFERENCE,
};
