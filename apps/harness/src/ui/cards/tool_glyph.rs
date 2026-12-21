use crate::server::event::ToolKind;
use ui_kit_gpui::glyph::TRASH;

pub const QUESTION: char = '\u{E3E8}';
const PENCIL_SIMPLE: char = '\u{E3B4}';
const FILE_TEXT: char = '\u{E23A}';
const SWAP: char = '\u{E83C}';
const MAGNIFYING_GLASS: char = '\u{E30C}';
const TERMINAL_WINDOW: char = '\u{EAE8}';
const BRAIN: char = '\u{E74E}';
const GLOBE: char = '\u{E288}';
const WRENCH: char = '\u{E5D4}';

pub fn of(kind: ToolKind) -> char {
    match kind {
        ToolKind::Read => FILE_TEXT,
        ToolKind::Edit => PENCIL_SIMPLE,
        ToolKind::Delete => TRASH,
        ToolKind::Move | ToolKind::SwitchMode => SWAP,
        ToolKind::Search => MAGNIFYING_GLASS,
        ToolKind::Execute => TERMINAL_WINDOW,
        ToolKind::Think => BRAIN,
        ToolKind::Fetch => GLOBE,
        ToolKind::Question => QUESTION,
        ToolKind::Other => WRENCH,
    }
}
