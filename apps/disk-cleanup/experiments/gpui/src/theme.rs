use std::borrow::Cow;
use std::sync::OnceLock;

use gpui::{App, Font, FontWeight, Rgba, SharedString, px};

const fn hex(c: u32) -> Rgba {
    Rgba {
        r: ((c >> 16) & 0xFF) as f32 / 255.0,
        g: ((c >> 8) & 0xFF) as f32 / 255.0,
        b: (c & 0xFF) as f32 / 255.0,
        a: 1.0,
    }
}

pub const CANVAS: Rgba = hex(0x18161F);
pub const PANEL: Rgba = hex(0x1F1D29);
pub const RAISED: Rgba = hex(0x2C2938);
pub const RAISED_HOVER: Rgba = hex(0x383447);
pub const LINE: Rgba = hex(0x322F40);
pub const LINE_STRONG: Rgba = hex(0x7668B8);
pub const SELECT: Rgba = hex(0x3D3655);

pub const TEXT: Rgba = hex(0xD8D5E3);
pub const TEXT_DIM: Rgba = hex(0x9590A6);
pub const TEXT_STRONG: Rgba = hex(0xF5F3FA);

pub const MASS: Rgba = hex(0xFF9A2E);
pub const REMOVE: Rgba = hex(0xF2508A);
pub const REMOVE_TEXT: Rgba = hex(0xFAB4CB);
pub const FREED: Rgba = hex(0x63C788);

pub const ICON_FOLDER: Rgba = hex(0x7C7696);
pub const ICON_FILE: Rgba = hex(0x6B6582);

pub const BAR_REST: f32 = 0.20;
pub const BAR_FOCUSED: f32 = 0.36;
pub const BAR_MARKED: f32 = 0.32;
pub const DRIVE_REST: f32 = 0.24;
pub const DRIVE_FOCUSED: f32 = 0.36;
pub const WINDOW_OUTLINE: f32 = 0.6;

pub mod text {
    pub const SCREEN_TITLE: f32 = 28.0;
    pub const HEADING: f32 = 20.0;
    pub const SECTION: f32 = 14.5;
    pub const BODY: f32 = 13.5;
    pub const ROW_NUMBER: f32 = 13.0;
    pub const ROW_UNIT: f32 = 12.0;
    pub const MONOSPACE: f32 = 12.5;
    pub const SMALL: f32 = 11.5;
    pub const ICON: f32 = 17.0;
}

pub const REGULAR: gpui::FontWeight = FontWeight(400.0);
pub const STRONG: gpui::FontWeight = FontWeight(600.0);

pub mod space {
    pub const ITEM_X: f32 = 8.0;
    pub const ITEM_Y: f32 = 6.0;
    pub const BUTTON_PAD_X: f32 = 10.0;
    pub const BUTTON_PAD_Y: f32 = 5.0;
    pub const CONTROL_HEIGHT: f32 = 28.0;
    pub const WIDE_BUTTON_HEIGHT: f32 = 32.0;
    pub const ROW_INSET_X: f32 = 6.0;
    pub const ROW_INSET_Y: f32 = 1.0;
    pub const DIALOG_PAD: f32 = 24.0;
    pub const DIALOG_WIDTH: f32 = 520.0;
    pub const METER_HEIGHT: f32 = 4.0;
    pub const WINDOW_MARGIN: f32 = 20.0;
    pub const MENU_MARGIN: f32 = 6.0;
}

pub mod radius {
    pub const ROW: f32 = 4.0;
    pub const BUTTON: f32 = 5.0;
    pub const CARD: f32 = 8.0;
    pub const MENU: f32 = 8.0;
    pub const DIALOG: f32 = 10.0;
    pub const METER: f32 = 2.0;
    pub const INSET: f32 = 6.0;
}

pub mod layout {
    pub const WINDOW_WIDTH: f32 = 1300.0;
    pub const WINDOW_HEIGHT: f32 = 800.0;
    pub const WINDOW_MIN_WIDTH: f32 = 700.0;
    pub const WINDOW_MIN_HEIGHT: f32 = 400.0;
    pub const TITLE_HEIGHT: f32 = 42.0;
    pub const TITLE_INSET: f32 = 14.0;
    pub const WINDOW_BUTTON_WIDTH: f32 = 46.0;
    pub const GRIP: f32 = 5.0;
    pub const COL_WIDTH: f32 = 304.0;
    pub const HEADER_HEIGHT: f32 = 34.0;
    pub const ROW_HEIGHT: f32 = 26.0;
    pub const UNIT_SLOT: f32 = 24.0;
    pub const INSPECTOR_WIDTH: f32 = 340.0;
    pub const INSPECTOR_MIN_WIDTH: f32 = 290.0;
    pub const INSPECTOR_PAD: f32 = 18.0;
    pub const KEYS_HEIGHT: f32 = 144.0;
    pub const STATUS_PAD_X: f32 = 14.0;
    pub const STATUS_PAD_Y: f32 = 5.0;
    pub const STATUS_SPACING: f32 = 18.0;
    pub const SCREEN_WIDTH: f32 = 560.0;
    pub const WELCOME_TOP: f32 = 0.14;
    pub const SCANNING_TOP: f32 = 0.22;
    pub const DRIVE_CARD_HEIGHT: f32 = 64.0;
    pub const DRIVE_ARROW_SLOT: f32 = 44.0;
    pub const DELETE_BAR_WIDTH: f32 = 160.0;
}

#[derive(Clone)]
pub struct Fonts {
    pub body: SharedString,
    pub icons: SharedString,
}

impl gpui::Global for Fonts {}

const PHOSPHOR: &[u8] = include_bytes!("../../../crates/ui-kit/assets/Phosphor.ttf");

pub fn install(cx: &mut App) {
    let system = cx.text_system();
    let _ = system.add_fonts(vec![Cow::Borrowed(PHOSPHOR)]);
    let names = system.all_font_names();
    let body = ["Bahnschrift", "Segoe UI"]
        .into_iter()
        .find(|want| names.iter().any(|n| n == want))
        .unwrap_or("Segoe UI");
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

pub fn body_metrics(weight: FontWeight) -> EmMetrics {
    let [regular, strong] = BODY_METRICS.get().copied().unwrap_or(
        [EmMetrics {
            ascent: 1.0,
            descent: -0.25,
        }; 2],
    );
    if weight.0 >= STRONG.0 { strong } else { regular }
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

pub fn split_size(text: &str) -> (&str, &str) {
    text.rsplit_once(' ').unwrap_or((text, ""))
}

pub fn size_color(unit: &str) -> Rgba {
    match unit {
        "B" | "KB" => TEXT_DIM,
        "MB" => TEXT,
        _ => TEXT_STRONG,
    }
}
