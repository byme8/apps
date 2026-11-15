use gpui::App;
use ui_kit_gpui::theme::{Palette, Theme, hex};

pub const PALETTE: Palette = Palette {
    canvas: hex(0x15181D),
    panel: hex(0x1B1F26),
    raised: hex(0x262B34),
    raised_hover: hex(0x313743),
    line: hex(0x2C323C),
    line_strong: hex(0x4F8FD6),
    select: hex(0x2A3A50),
    text: hex(0xD6DAE1),
    text_dim: hex(0x8E96A3),
    text_strong: hex(0xF3F5F8),
    accent: hex(0x4FB3FF),
    danger: hex(0xF2508A),
    danger_text: hex(0xFAB4CB),
    success: hex(0x63C788),
    icon: hex(0x77808E),
    icon_dim: hex(0x646C79),
};

pub mod layout {
    pub const WINDOW_WIDTH: f32 = 680.0;
    pub const WINDOW_HEIGHT: f32 = 440.0;
}

pub fn install(cx: &mut App) {
    ui_kit_gpui::theme::install(
        cx,
        Theme {
            palette: PALETTE,
            body_preference: &["Bahnschrift", "Segoe UI"],
        },
    );
}
