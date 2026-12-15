use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

use gpui::{App, Rgba, Subscription, Window, WindowAppearance};

use crate::categorical;
use crate::syntax::SyntaxColors;
use crate::theme::{Palette, hex};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fills {
    pub column_bar_rest: f32,
    pub column_bar_focused: f32,
    pub column_bar_marked: f32,
    pub graph_fill: f32,
    pub stacked_fill: f32,
    pub stacked_highlight: f32,
    pub stacked_dim: f32,
    pub stacked_dim_edge: f32,
    pub scrollbar_track: f32,
    pub window_outline: f32,
    pub dialog_backdrop: f32,
}

impl Fills {
    pub const DARK: Fills = Fills {
        column_bar_rest: 0.19,
        column_bar_focused: 0.36,
        column_bar_marked: 0.23,
        graph_fill: 0.20,
        stacked_fill: 0.55,
        stacked_highlight: 0.85,
        stacked_dim: 0.16,
        stacked_dim_edge: 0.35,
        scrollbar_track: 0.85,
        window_outline: 0.6,
        dialog_backdrop: 0.64,
    };

    pub const LIGHT: Fills = Fills {
        column_bar_rest: 0.14,
        column_bar_focused: 0.30,
        column_bar_marked: 0.18,
        graph_fill: 0.28,
        stacked_fill: 0.65,
        stacked_highlight: 0.92,
        stacked_dim: 0.20,
        stacked_dim_edge: 0.42,
        scrollbar_track: 0.92,
        window_outline: 0.55,
        dialog_backdrop: 0.60,
    };
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SeriesColors {
    pub colors: [Rgba; 8],
    pub other: Rgba,
}

impl SeriesColors {
    pub const DARK: SeriesColors = SeriesColors {
        colors: categorical::SERIES,
        other: categorical::OTHER,
    };

    pub const LIGHT: SeriesColors = SeriesColors {
        colors: [
            hex(0x074BFF),
            hex(0x888E00),
            hex(0x7F4573),
            hex(0x138EDB),
            hex(0x661E1D),
            hex(0x4003B9),
            hex(0x551A68),
            hex(0x765700),
        ],
        other: hex(0x7D8486),
    };

    pub fn color(&self, index: usize) -> Rgba {
        self.colors[index % self.colors.len()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mode {
    pub kind: ModeKind,
    pub palette: Palette,
    pub fills: Fills,
    pub series: SeriesColors,
    pub syntax: SyntaxColors,
}

impl Mode {
    pub const fn dark(palette: Palette) -> Mode {
        Mode {
            kind: ModeKind::Dark,
            palette,
            fills: Fills::DARK,
            series: SeriesColors::DARK,
            syntax: SyntaxColors::DARK,
        }
    }

    pub const fn light(palette: Palette) -> Mode {
        Mode {
            kind: ModeKind::Light,
            palette,
            fills: Fills::LIGHT,
            series: SeriesColors::LIGHT,
            syntax: SyntaxColors::LIGHT,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModeKind {
    Dark,
    Light,
}

impl From<WindowAppearance> for ModeKind {
    fn from(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Light | WindowAppearance::VibrantLight => ModeKind::Light,
            WindowAppearance::Dark | WindowAppearance::VibrantDark => ModeKind::Dark,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}

struct Modes {
    dark: Mode,
    light: Mode,
}

static MODES: OnceLock<Modes> = OnceLock::new();
static ACTIVE: AtomicU8 = AtomicU8::new(KIND_DARK);
static CHOSEN: AtomicU8 = AtomicU8::new(CHOSEN_DARK);

const KIND_DARK: u8 = 0;
const KIND_LIGHT: u8 = 1;
const CHOSEN_SYSTEM: u8 = 0;
const CHOSEN_LIGHT: u8 = 1;
const CHOSEN_DARK: u8 = 2;

pub(crate) fn store(dark: Mode, light: Mode) {
    if let Err(rejected) = MODES.set(Modes { dark, light }) {
        let kept = MODES.get().expect("set failed, so a value is stored");
        debug_assert!(
            kept.dark == rejected.dark && kept.light == rejected.light,
            "ui_kit_gpui::theme::install called twice with different themes"
        );
    }
}

fn slot() -> ModeKind {
    match ACTIVE.load(Ordering::Relaxed) {
        KIND_LIGHT => ModeKind::Light,
        _ => ModeKind::Dark,
    }
}

pub fn mode() -> ModeKind {
    MODES.get().map_or(slot(), |m| active_in(m).kind)
}

fn active_in(modes: &Modes) -> &Mode {
    match slot() {
        ModeKind::Dark => &modes.dark,
        ModeKind::Light => &modes.light,
    }
}

pub fn active() -> &'static Mode {
    active_in(
        MODES
            .get()
            .expect("ui_kit_gpui::theme::install was not called"),
    )
}

pub fn palette() -> &'static Palette {
    &active().palette
}

pub fn fills() -> &'static Fills {
    MODES.get().map_or(&Fills::DARK, |m| &active_in(m).fills)
}

pub fn series() -> &'static SeriesColors {
    MODES
        .get()
        .map_or(&SeriesColors::DARK, |m| &active_in(m).series)
}

pub fn syntax_colors() -> &'static SyntaxColors {
    MODES
        .get()
        .map_or(&SyntaxColors::DARK, |m| &active_in(m).syntax)
}

pub fn appearance() -> Appearance {
    match CHOSEN.load(Ordering::Relaxed) {
        CHOSEN_SYSTEM => Appearance::System,
        CHOSEN_LIGHT => Appearance::Light,
        _ => Appearance::Dark,
    }
}

fn apply(kind: ModeKind, cx: &mut App) {
    let code = match kind {
        ModeKind::Dark => KIND_DARK,
        ModeKind::Light => KIND_LIGHT,
    };
    let previous = ACTIVE.swap(code, Ordering::Relaxed);
    let changed = match MODES.get() {
        Some(modes) => {
            ACTIVE.store(previous, Ordering::Relaxed);
            let before = active_in(modes);
            ACTIVE.store(code, Ordering::Relaxed);
            active_in(modes) != before
        }
        None => previous != code,
    };
    if changed {
        cx.refresh_windows();
        crate::frame::sync_all(cx);
    }
}

pub fn set_appearance(appearance: Appearance, cx: &mut App) {
    let (code, kind) = match appearance {
        Appearance::System => (CHOSEN_SYSTEM, ModeKind::from(cx.window_appearance())),
        Appearance::Light => (CHOSEN_LIGHT, ModeKind::Light),
        Appearance::Dark => (CHOSEN_DARK, ModeKind::Dark),
    };
    CHOSEN.store(code, Ordering::Relaxed);
    apply(kind, cx);
}

pub fn follow_system(window: &Window, cx: &mut App) -> Subscription {
    if appearance() == Appearance::System {
        apply(window.appearance().into(), cx);
    }
    window.observe_window_appearance(|window, cx| {
        if appearance() == Appearance::System {
            apply(window.appearance().into(), cx);
        }
    })
}
