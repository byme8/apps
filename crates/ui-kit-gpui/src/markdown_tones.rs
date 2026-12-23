use gpui::Rgba;

use crate::theme::{self, ModeKind, palette};

const BODY_ALPHA: f32 = 0.9;
const QUOTE_EDGE_ALPHA: f32 = 0.315;
const CODE_BACKING_ALPHA: f32 = 0.1;
const TABLE_EDGE_DARK: f32 = 0.33;
const TABLE_EDGE_LIGHT: f32 = 0.6;

pub(crate) fn body_color() -> Rgba {
    let mut color = palette().text;
    color.a = BODY_ALPHA;
    color
}

pub(crate) fn table_edge() -> Rgba {
    let p = palette();
    let share = match theme::mode() {
        ModeKind::Dark => TABLE_EDGE_DARK,
        ModeKind::Light => TABLE_EDGE_LIGHT,
    };
    theme::lerp(p.canvas, p.line, share)
}

pub(crate) fn rule_color() -> Rgba {
    let p = palette();
    match theme::mode() {
        ModeKind::Dark => p.line_strong,
        ModeKind::Light => p.line,
    }
}

pub(crate) fn link_color() -> Rgba {
    gpui::rgb(match theme::mode() {
        ModeKind::Dark => 0x50_a2_ff,
        ModeKind::Light => 0x14_47_e6,
    })
}

pub(crate) fn quote_edge() -> Rgba {
    theme::tint(palette().text, QUOTE_EDGE_ALPHA)
}

pub(crate) fn code_backing_color() -> Rgba {
    theme::tint(palette().text, CODE_BACKING_ALPHA)
}

pub(crate) struct TaskTones {
    pub edge: Rgba,
    pub fill: Rgba,
    pub tick: Rgba,
}

pub(crate) fn task_tones(done: bool) -> TaskTones {
    let (edge, fill, tick) = match (theme::mode(), done) {
        (ModeKind::Dark, true) => (0x75_75_75, 0x75_75_75, 0x3b_3b_3b),
        (ModeKind::Dark, false) => (0x62_62_62, 0x3b_3b_3b, 0x3b_3b_3b),
        (ModeKind::Light, true) => (0xd1_d1_d1, 0xd1_d1_d1, 0xed_ed_ed),
        (ModeKind::Light, false) => (0xd0_d0_d0, 0xf7_f7_f7, 0xf7_f7_f7),
    };
    TaskTones {
        edge: gpui::rgb(edge),
        fill: gpui::rgb(fill),
        tick: gpui::rgb(tick),
    }
}

pub(crate) fn code_edge() -> Rgba {
    match theme::mode() {
        ModeKind::Dark => Rgba::default(),
        ModeKind::Light => palette().line,
    }
}
