use gpui::{Context, Div, Stateful, Toggled, prelude::*};

use crate::app::{Action, App};
use crate::project::Track;
use crate::theme;
use crate::ui_bar::icon;

const WAVEFORM: char = '\u{E802}';

pub fn switch(app: &App, track: &Track, cx: &mut Context<App>) -> Option<Stateful<Div>> {
    if app.filters_of(track).is_empty() {
        return None;
    }
    let pal = theme::palette();
    let (color, processed) = if app.originals.contains(&track.id) {
        (pal.text_dim, Toggled::False)
    } else {
        (pal.accent, Toggled::True)
    };
    let button = icon(
        ("lane-flow", track.id),
        WAVEFORM,
        Some(color),
        "Processed or original sound",
        true,
        cx,
        Action::ToggleOriginal(track.id),
    );
    Some(button.aria_toggled(processed))
}
