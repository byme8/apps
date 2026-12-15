use std::borrow::Cow;
use std::sync::OnceLock;

use gpui::{App, Font, FontWeight, Rgba, SharedString, px};

pub const fn hex(c: u32) -> Rgba {
    Rgba {
        r: ((c >> 16) & 0xFF) as f32 / 255.0,
        g: ((c >> 8) & 0xFF) as f32 / 255.0,
        b: (c & 0xFF) as f32 / 255.0,
        a: 1.0,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub canvas: Rgba,
    pub panel: Rgba,
    pub raised: Rgba,
    pub raised_hover: Rgba,
    pub line: Rgba,
    pub line_strong: Rgba,
    pub select: Rgba,
    pub text: Rgba,
    pub text_dim: Rgba,
    pub text_strong: Rgba,
    pub accent: Rgba,
    pub primary: Rgba,
    pub danger: Rgba,
    pub danger_text: Rgba,
    pub success: Rgba,
    pub modified: Rgba,
    pub icon: Rgba,
    pub icon_dim: Rgba,
    pub on_fill: Rgba,
    pub control: Rgba,
    pub control_hover: Rgba,
    pub control_active: Rgba,
    pub control_line: Rgba,
}

pub const fn hex_alpha(c: u32, alpha: f32) -> Rgba {
    Rgba { a: alpha, ..hex(c) }
}

pub use crate::syntax::{SyntaxColors, SyntaxRole, syntax};
pub use crate::theme_mode::{
    Appearance, Fills, Mode, ModeKind, SeriesColors, active, appearance, fills, follow_system,
    mode, palette, series, set_appearance, syntax_colors,
};

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub dark: Mode,
    pub light: Mode,
    pub body_preference: &'static [&'static str],
}

impl Theme {
    pub const fn dark_only(palette: Palette, body_preference: &'static [&'static str]) -> Theme {
        Theme {
            dark: Mode::dark(palette),
            light: Mode::dark(palette),
            body_preference,
        }
    }
}

pub mod text {
    pub const SCREEN_TITLE: f32 = 28.0;
    pub const HEADING: f32 = 20.0;
    pub const SECTION: f32 = 16.0;
    pub const BODY: f32 = 13.0;
    pub const ROW_NUMBER: f32 = 13.5;
    pub const ROW_UNIT: f32 = 11.5;
    pub const MONOSPACE: f32 = 12.5;
    pub const SMALL: f32 = 11.5;
    pub const ICON: f32 = 15.0;
    pub const LINE_BODY: f32 = 18.0;
    pub const LINE_SMALL: f32 = 16.0;
}

pub const REGULAR: FontWeight = FontWeight(400.0);
pub const MEDIUM: FontWeight = FontWeight(500.0);
pub const STRONG: FontWeight = FontWeight(600.0);
pub const DISABLED_ALPHA: f32 = 0.8;

pub mod stroke {
    pub const HAIRLINE: f32 = 1.0;
    pub const ICON: f32 = 1.2;
    pub const MARK: f32 = 1.6;
    pub const BOLD: f32 = 2.0;
}

pub mod space {
    pub const EDGE: f32 = 14.0;
    pub const ITEM_X: f32 = 8.0;
    pub const ITEM_Y: f32 = 6.0;
    pub const BUTTON_PAD_X: f32 = 10.0;
    pub const BUTTON_PAD_Y: f32 = 5.0;
    pub const CONTROL_HEIGHT: f32 = 28.0;
    pub const WIDE_BUTTON_HEIGHT: f32 = 32.0;
    pub const ROW_INSET_X: f32 = 6.0;
    pub const ROW_INSET_Y: f32 = 1.0;
    pub const DIALOG_PAD: f32 = 16.0;
    pub const DIALOG_WIDTH: f32 = 520.0;
    pub const METER_HEIGHT: f32 = 4.0;
    pub const WINDOW_MARGIN: f32 = 20.0;
    pub const MENU_MARGIN: f32 = 4.0;
    pub const MENU_SHORTCUT_GAP: f32 = 24.0;
    pub const INSET_PAD: f32 = 12.0;
    pub const INSET_PAD_Y: f32 = 8.0;
    pub const POPOVER_WIDTH: f32 = 440.0;
    pub const POPOVER_PAD: f32 = 8.0;
}

pub mod radius {
    pub const ROW: f32 = 6.0;
    pub const BUTTON: f32 = 6.0;
    pub const FIELD: f32 = 6.0;
    pub const CARD: f32 = 10.0;
    pub const MENU: f32 = 10.0;
    pub const TIP: f32 = 8.0;
    pub const DIALOG: f32 = 12.0;
    pub const METER: f32 = 2.0;
    pub const INSET: f32 = 12.0;
    pub const MARK: f32 = 4.0;
}

pub mod layout {
    pub const UNIT_SLOT: f32 = 24.0;
}

#[derive(Clone)]
pub struct Fonts {
    pub body: SharedString,
    pub icons: SharedString,
}

impl gpui::Global for Fonts {}

const PHOSPHOR: &[u8] = include_bytes!("../assets/Phosphor.ttf");

pub fn install(cx: &mut App, theme: Theme) {
    crate::theme_mode::store(theme.dark, theme.light);
    let system = cx.text_system();
    let _ = system.add_fonts(vec![Cow::Borrowed(PHOSPHOR)]);
    let names = system.all_font_names();
    let fallback = theme.body_preference.last().copied().unwrap_or("Segoe UI");
    let body = theme
        .body_preference
        .iter()
        .copied()
        .find(|want| names.iter().any(|n| n == want))
        .unwrap_or(fallback);
    let icons = names
        .iter()
        .find(|n| n.starts_with("Phosphor"))
        .cloned()
        .unwrap_or_else(|| "Phosphor".into());
    let em = |weight: FontWeight| {
        let id = system.resolve_font(&Font {
            weight,
            ..gpui::font(body)
        });
        let probe = px(100.0);
        EmMetrics {
            ascent: f32::from(system.ascent(id, probe)) / 100.0,
            descent: f32::from(system.descent(id, probe)) / 100.0,
        }
    };
    let _ = BODY_METRICS.set([em(REGULAR), em(STRONG)]);
    let _ = ICON_FAMILY.set(icons.clone().into());
    cx.set_global(Fonts {
        body: body.into(),
        icons: icons.into(),
    });
}

#[derive(Clone, Copy, Debug)]
pub struct EmMetrics {
    pub ascent: f32,
    pub descent: f32,
}

static BODY_METRICS: OnceLock<[EmMetrics; 2]> = OnceLock::new();
static ICON_FAMILY: OnceLock<SharedString> = OnceLock::new();

pub(crate) fn icon_family() -> SharedString {
    ICON_FAMILY
        .get()
        .cloned()
        .unwrap_or_else(|| "Phosphor".into())
}

pub fn body_metrics(weight: FontWeight) -> EmMetrics {
    let [regular, strong] = BODY_METRICS.get().copied().unwrap_or(
        [EmMetrics {
            ascent: 1.0,
            descent: -0.25,
        }; 2],
    );
    if weight.0 >= STRONG.0 {
        strong
    } else {
        regular
    }
}

// BUG: gpui's font-metric descent is negative on Windows (direct_write.rs:612) while the line layout that
// paints the text uses a positive one (direct_write.rs:544), so take the magnitude.
pub fn baseline_from_top(weight: FontWeight, size: f32, line_height: f32) -> f32 {
    let m = body_metrics(weight);
    (line_height + (m.ascent - m.descent.abs()) * size) / 2.0
}

pub fn fonts(cx: &App) -> &Fonts {
    cx.global::<Fonts>()
}

pub fn tint(color: Rgba, alpha: f32) -> Rgba {
    Rgba {
        a: color.a * alpha,
        ..color
    }
}

pub fn lerp(from: Rgba, to: Rgba, t: f32) -> Rgba {
    let t = t.clamp(0.0, 1.0);
    let mix = |a: f32, b: f32| a + (b - a) * t;
    Rgba {
        r: mix(from.r, to.r),
        g: mix(from.g, to.g),
        b: mix(from.b, to.b),
        a: mix(from.a, to.a),
    }
}

fn luminance(c: Rgba) -> f32 {
    let lin = |v: f32| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
}

pub fn contrast(a: Rgba, b: Rgba) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

pub fn split_size(text: &str) -> (&str, &str) {
    text.rsplit_once(' ').unwrap_or((text, ""))
}

pub fn size_color(unit: &str) -> Rgba {
    let p = palette();
    match unit {
        "B" | "KB" => p.text_dim,
        "MB" => p.text,
        _ => p.text_strong,
    }
}
