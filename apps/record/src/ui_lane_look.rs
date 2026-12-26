use std::sync::Arc;

use gpui::{Div, Rgba, SharedString, div, prelude::*};
use ui_kit_gpui::theme::text;

use crate::app::{App, Loaded, Processing, Source};
use crate::project::Track;
use crate::theme;

const NOTE: f32 = 12.0;
const REASON: f32 = 11.0;

pub struct Look {
    pub color: Rgba,
    pub loaded: Option<Arc<Loaded>>,
    pub note: Option<Div>,
    pub label: Option<(SharedString, Rgba)>,
}

pub fn look(app: &App, track: &Track, selected: bool) -> Look {
    let pal = theme::palette();
    let shown = app.shown(track);
    let fresh = app.fresh_takes.contains(&track.id);
    let color = match (track.muted || shown.original, fresh) {
        (true, _) => pal.text_dim,
        (false, true) => theme::lerp(pal.danger, pal.accent, app.phase.take),
        (false, false) => pal.accent,
    };
    let quiet = if selected { pal.text } else { pal.text_dim };
    let note = match app.source(track) {
        Some(Source::Ready(_)) => None,
        Some(Source::Failed(e)) => Some(
            div()
                .flex()
                .flex_col()
                .items_center()
                .child(theme::label(
                    "Source file missing or unreadable",
                    NOTE,
                    pal.danger_text,
                ))
                .child(theme::label(e.clone(), REASON, quiet)),
        ),
        _ => Some(div().child(theme::label("Reading...", NOTE, quiet))),
    };
    let label = match shown.failed {
        Some(problem) => Some((problem.into(), pal.danger_text)),
        None => shown.processing.map(|processing| {
            let label = match processing {
                Processing::Waiting => "Processing...".into(),
                Processing::Denoising(percent) => format!("Processing... {percent}%").into(),
            };
            (label, pal.text)
        }),
    };
    Look {
        color,
        loaded: shown.loaded,
        note,
        label,
    }
}

pub fn strip_label((label, color): (SharedString, Rgba)) -> Div {
    theme::label(label, text::ROW_UNIT, color)
        .px(gpui::px(ui_kit_gpui::theme::space::ITEM_X))
        .line_height(gpui::px(crate::ui_lane::STRIP))
        .truncate()
}
