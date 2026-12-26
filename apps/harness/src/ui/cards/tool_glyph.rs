use gpui::Rgba;
use ui_kit_gpui::glyph::{CHAT, QUESTION, TRASH};
use ui_kit_gpui::theme::{self, ModeKind, palette, tint};

use crate::server::event::ToolKind;

const ALPHA_DARK: f32 = 0.7;
const ALPHA_LIGHT: f32 = 0.88;
const FAILED_ALPHA: f32 = 0.6;
const EYE: char = '\u{E220}';
const NOTE_PENCIL: char = '\u{E34C}';
const SWAP: char = '\u{E83C}';
const MAGNIFYING_GLASS: char = '\u{E30C}';
const TERMINAL: char = '\u{E47E}';
const BRAIN: char = '\u{E74E}';
const GLOBE: char = '\u{E288}';
const WRENCH: char = '\u{E5D4}';

pub fn color(is_failed: bool) -> Rgba {
    let p = palette();
    if is_failed {
        return tint(p.danger_text, FAILED_ALPHA);
    }
    let alpha = match theme::mode() {
        ModeKind::Dark => ALPHA_DARK,
        ModeKind::Light => ALPHA_LIGHT,
    };
    tint(p.icon, alpha)
}

pub fn of(kind: ToolKind) -> char {
    match kind {
        ToolKind::Read => EYE,
        ToolKind::Edit => NOTE_PENCIL,
        ToolKind::Delete => TRASH,
        ToolKind::Move | ToolKind::SwitchMode => SWAP,
        ToolKind::Search | ToolKind::LookUp => MAGNIFYING_GLASS,
        ToolKind::Execute => TERMINAL,
        ToolKind::Think => BRAIN,
        ToolKind::Fetch => GLOBE,
        ToolKind::Question => QUESTION,
        ToolKind::Thread => CHAT,
        ToolKind::Other => WRENCH,
    }
}
