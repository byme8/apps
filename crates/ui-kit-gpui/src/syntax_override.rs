use std::sync::RwLock;

use gpui::App;

use crate::syntax::SyntaxColors;
use crate::theme_mode::{MODES, ModeKind, active_in, mode};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SyntaxPair {
    pub dark: SyntaxColors,
    pub light: SyntaxColors,
}

impl SyntaxPair {
    pub fn for_mode(&self, kind: ModeKind) -> SyntaxColors {
        match kind {
            ModeKind::Dark => self.dark,
            ModeKind::Light => self.light,
        }
    }
}

static OVERRIDE: RwLock<Option<SyntaxPair>> = RwLock::new(None);

pub fn base_syntax() -> SyntaxColors {
    MODES
        .get()
        .map_or(SyntaxColors::DARK, |m| active_in(m).syntax)
}

pub fn base_pair() -> SyntaxPair {
    MODES.get().map_or(
        SyntaxPair {
            dark: SyntaxColors::DARK,
            light: SyntaxColors::LIGHT,
        },
        |m| SyntaxPair {
            dark: m.dark.syntax,
            light: m.light.syntax,
        },
    )
}

pub fn syntax_override() -> Option<SyntaxPair> {
    *OVERRIDE.read().unwrap_or_else(|e| e.into_inner())
}

pub fn syntax_colors() -> SyntaxColors {
    match syntax_override() {
        Some(pair) => pair.for_mode(mode()),
        None => base_syntax(),
    }
}

pub fn set_syntax_override(pair: Option<SyntaxPair>, cx: &mut App) {
    let mut slot = OVERRIDE.write().unwrap_or_else(|e| e.into_inner());
    if *slot == pair {
        return;
    }
    *slot = pair;
    drop(slot);
    cx.refresh_windows();
}
