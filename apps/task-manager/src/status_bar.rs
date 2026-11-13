use gpui::{IntoElement, ParentElement, Rgba, SharedString, Styled, div, px};
use ui_kit_gpui::theme::{palette, text};

use crate::format;
use crate::settings::Speed;
use crate::shell::{Shell, Tone};
use crate::theme::layout;

const PAUSED_NOTICE: &str = "Paused. Press Ctrl+P to resume.";
const SETTINGS_PAUSED: &str = "Settings changes are paused during the restart.";

impl Shell {
    pub fn status_line(&self) -> (SharedString, Rgba) {
        let p = palette();
        if self.restarting {
            return (SETTINGS_PAUSED.into(), p.text);
        }
        match (&self.event, self.filter_status(), self.settings.speed) {
            (Some((text, Tone::Danger)), ..) => (text.clone(), p.danger),
            (Some((text, Tone::Text)), ..) => (text.clone(), p.text),
            (Some((text, Tone::Dim)), ..) => (text.clone(), p.text_dim),
            (None, Some(showing), _) => (showing.into(), p.text),
            (None, None, Speed::Paused) => (PAUSED_NOTICE.into(), p.text),
            (None, None, _) => (SharedString::default(), p.text_dim),
        }
    }

    pub fn status_bar(&self) -> impl IntoElement {
        let p = palette();
        let (left, color) = self.status_line();
        let t = &self.model.totals;
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .gap(px(layout::STATUS_GAP))
            .px(px(layout::STATUS_PAD_X))
            .py(px(layout::STATUS_PAD_Y))
            .bg(p.panel)
            .border_t_1()
            .border_color(p.line)
            .text_size(px(text::BODY))
            .text_color(p.text_dim)
            .whitespace_nowrap()
            .child(div().min_w_0().truncate().text_color(color).child(left))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .gap(px(layout::STATUS_GAP))
                    .child(format::count(self.model.tree.nodes.len()))
                    .child(format::status_cpu(t.cpu))
                    .child(format::status_memory(t.memory_used, t.memory_total)),
            )
    }
}
