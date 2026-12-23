use gpui::{Background, Rgba, linear_color_stop, linear_gradient};

use crate::theme::{self, Mode, ModeKind, Palette, Theme, hex, hex_alpha};

const DARK_ACCENT: Rgba = hex(0x5080F3);
const LIGHT_ACCENT: Rgba = hex(0x1B4ED8);
const DARK_SELECT_TEXT_ALPHA: f32 = 0.26;
const LIGHT_SELECT_TEXT_ALPHA: f32 = 0.20;

const fn at_alpha(color: Rgba, a: f32) -> Rgba {
    Rgba { a, ..color }
}

pub const DARK: Palette = Palette {
    canvas: hex(0x000000),
    sidebar: hex(0x000000),
    panel: hex(0x0A0A0A),
    popover: hex(0x111111),
    raised: hex(0x1E1E1E),
    raised_hover: hex(0x2A2A2A),
    line: hex(0x242424),
    line_strong: hex(0xA1A1A1),
    select: hex_alpha(0xFFFFFF, 0.10),
    select_text: at_alpha(DARK_ACCENT, DARK_SELECT_TEXT_ALPHA),
    text: hex(0xF5F5F5),
    text_dim: hex(0xA1A1A1),
    text_strong: hex(0xFFFFFF),
    accent: DARK_ACCENT,
    primary: hex(0x346BF1),
    danger: hex(0xDA3940),
    danger_text: hex(0xFF6467),
    stop: hex(0xE23B43),
    success: hex(0x00BC7D),
    modified: hex(0xFFB900),
    asking: hex(0xA3B3FF),
    icon: hex(0xA1A1A1),
    icon_dim: hex(0x7D7D86),
    on_fill: hex(0xFFFFFF),
    control: hex_alpha(0xFFFFFF, 0.035),
    control_hover: hex(0x1E1E1E),
    control_active: hex(0x292929),
    control_line: hex_alpha(0xFFFFFF, 0.11),
};

pub const LIGHT: Palette = Palette {
    canvas: hex(0xFCFCFC),
    sidebar: hex(0xFAFAFA),
    panel: hex(0xFAFAFA),
    popover: hex(0xFFFFFF),
    raised: hex(0xEBEBED),
    raised_hover: hex(0xE4E4E7),
    line: hex(0xE4E4E7),
    line_strong: hex(0x8E8E96),
    select: hex_alpha(0x000000, 0.06),
    select_text: at_alpha(LIGHT_ACCENT, LIGHT_SELECT_TEXT_ALPHA),
    text: hex(0x18181B),
    text_dim: hex(0x696972),
    text_strong: hex(0x09090B),
    accent: LIGHT_ACCENT,
    primary: hex(0x1B4ED8),
    danger: hex(0xE42831),
    danger_text: hex(0xC10007),
    stop: hex(0xFB414A),
    success: hex(0x007A55),
    modified: hex(0xB34A00),
    asking: hex(0x4F39F6),
    icon: hex(0x696972),
    icon_dim: hex(0x8E8E98),
    on_fill: hex(0xFFFFFF),
    control: hex(0xFFFFFF),
    control_hover: hex(0xF4F4F5),
    control_active: hex(0xE4E4E7),
    control_line: hex(0xD4D4D8),
};

const GLOW_ANGLE: f32 = 96.0;
const GLOW_ALPHA: f32 = 0.5;
const GLOW_LEADING_STOP: f32 = 0.3984;

pub fn glow() -> Background {
    let (leading, trailing) = match theme::mode() {
        ModeKind::Dark => (hex(0x1E2F66), hex(0x2A1E5C)),
        ModeKind::Light => (hex(0xDCE6FF), hex(0xE9E4FF)),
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
#[cfg(target_os = "windows")]
pub const BODY_PREFERENCE: &[&str] = &["Inter", "Segoe UI"];
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub const BODY_PREFERENCE: &[&str] = &["Bahnschrift", "Segoe UI"];

pub const fn with_accent(dark: Rgba, light: Rgba) -> Theme {
    Theme {
        dark: Mode::dark(Palette {
            accent: dark,
            select_text: at_alpha(dark, DARK_SELECT_TEXT_ALPHA),
            ..DARK
        }),
        light: Mode::light(Palette {
            accent: light,
            select_text: at_alpha(light, LIGHT_SELECT_TEXT_ALPHA),
            ..LIGHT
        }),
        body_preference: BODY_PREFERENCE,
    }
}

pub const THEME: Theme = Theme {
    dark: Mode::dark(DARK),
    light: Mode::light(LIGHT),
    body_preference: BODY_PREFERENCE,
};
