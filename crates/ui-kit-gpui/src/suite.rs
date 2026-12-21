use gpui::{Background, Rgba, linear_color_stop, linear_gradient};

use crate::theme::{self, Mode, ModeKind, Palette, Theme, hex, hex_alpha};

const DARK_ACCENT: Rgba = hex(0x8F5CFF);
const LIGHT_ACCENT: Rgba = hex(0x6D3BF5);
const DARK_SELECT_TEXT_ALPHA: f32 = 0.26;
const LIGHT_SELECT_TEXT_ALPHA: f32 = 0.20;

const fn at_alpha(color: Rgba, a: f32) -> Rgba {
    Rgba { a, ..color }
}

pub const DARK: Palette = Palette {
    canvas: hex(0x000000),
    panel: hex(0x0E0E0E),
    raised: hex(0x1C1C1C),
    raised_hover: hex(0x2A2A2A),
    line: hex(0x333333),
    line_strong: hex(0x9A9A9A),
    select: hex_alpha(0xFFFFFF, 0.14),
    select_text: at_alpha(DARK_ACCENT, DARK_SELECT_TEXT_ALPHA),
    text: hex(0xE6E6E6),
    text_dim: hex(0xA3A3A3),
    text_strong: hex(0xF5F5F5),
    accent: DARK_ACCENT,
    primary: hex(0xFFFFFF),
    danger: hex(0xFF5058),
    danger_text: hex(0xFF817F),
    success: hex(0x00A55E),
    modified: hex(0xDD7303),
    icon: hex(0xE6E6E6),
    icon_dim: hex(0xA3A3A3),
    on_fill: hex(0x000000),
    control: hex(0x1C1C1C),
    control_hover: hex(0x2A2A2A),
    control_active: hex(0x3A3A3A),
    control_line: hex(0x9A9A9A),
};

pub const LIGHT: Palette = Palette {
    canvas: hex(0xFFFFFF),
    panel: hex(0xF3F3F3),
    raised: hex(0xEBEBEB),
    raised_hover: hex(0xDEDEDE),
    line: hex(0xD6D6D6),
    line_strong: hex(0x7A7A7A),
    select: hex_alpha(0x000000, 0.10),
    select_text: at_alpha(LIGHT_ACCENT, LIGHT_SELECT_TEXT_ALPHA),
    text: hex(0x303030),
    text_dim: hex(0x5E5E5E),
    text_strong: hex(0x111111),
    accent: LIGHT_ACCENT,
    primary: hex(0x000000),
    danger: hex(0xDD0030),
    danger_text: hex(0xB20024),
    success: hex(0x007F47),
    modified: hex(0xAB5703),
    icon: hex(0x6B6B6B),
    icon_dim: hex(0x8F8F8F),
    on_fill: hex(0xFFFFFF),
    control: hex(0xFFFFFF),
    control_hover: hex(0xE5E5E5),
    control_active: hex(0xD4D4D4),
    control_line: hex(0x7A7A7A),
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
