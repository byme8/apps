use gpui::prelude::FluentBuilder;
use gpui::{IntoElement, ParentElement, Rgba, SharedString, Styled, div, px};
use ui_kit_gpui::chrome;
use ui_kit_gpui::theme::palette;

use crate::format;
use crate::settings::Speed;
use crate::shell::{Shell, Tone};

const PAUSED_NOTICE: &str = "Paused. Press Ctrl+P to resume.";
const SETTINGS_PAUSED: &str = "Settings changes are paused during the restart.";

impl Shell {
    pub fn status_line(&self) -> (SharedString, Rgba) {
        let p = palette();
        if self.restarting {
            return (SETTINGS_PAUSED.into(), p.text);
        }
        match (&self.event, self.filter_status(), self.settings.speed) {
            (Some((text, Tone::Danger)), ..) => (text.clone(), p.danger_text),
            (Some((text, Tone::Text)), ..) => (text.clone(), p.text),
            (Some((text, Tone::Dim)), ..) => (text.clone(), p.text_dim),
            (None, Some(showing), _) => (showing.into(), p.text),
            (None, None, Speed::Paused) => (PAUSED_NOTICE.into(), p.text),
            (None, None, _) => (SharedString::default(), p.text_dim),
        }
    }

    pub fn status_bar(&self) -> impl IntoElement {
        let (left, color) = self.status_line();
        let t = &self.model.totals;
        let performance = self.performance_shown();
        chrome::status_bar()
            .child(div().min_w_0().truncate().text_color(color).child(left))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .gap(px(chrome::STATUS_GAP))
                    .child(format::count(self.model.tree.nodes.len()))
                    .when(performance, |d| {
                        d.child(format::status_cpu(t.cpu))
                            .child(format::status_memory(t.memory_used, t.memory_total))
                    }),
            )
    }
}
