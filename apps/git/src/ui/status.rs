use gpui::{IntoElement, ParentElement, Styled, div, px};
use ui_kit_gpui::theme::{palette, text};

use super::format;
use super::shell::Shell;

const PAD_X: f32 = 14.0;
const PAD_Y: f32 = 5.0;
const GAP: f32 = 18.0;

impl Shell {
    pub fn status_bar(&self) -> impl IntoElement + use<> {
        let p = palette();
        let total = self.log.commits.len();
        let (left, color) = if self.repo.is_none() {
            (String::new(), p.text_dim)
        } else if let Some(e) = &self.log.error {
            (format!("The history could not be read: {e}"), p.danger_text)
        } else if self.log.filtered() {
            let more = if self.log.loading {
                ", still loading"
            } else {
                ""
            };
            (
                format!(
                    "Showing {} of {}{more}.",
                    format::count(self.log.len()),
                    format::commits(total)
                ),
                p.text,
            )
        } else if self.log.loading {
            (
                format!("Loading history... {}", format::commits(total)),
                p.text,
            )
        } else {
            (format::commits(total), p.text_dim)
        };
        let head = self
            .repo
            .as_ref()
            .filter(|_| !(self.meta_loading && self.head.hash.is_none()))
            .map(|_| match &self.head.branch {
                Some(b) => format!("On {b}"),
                None => match &self.head.hash {
                    Some(h) => format!("Detached at {}", format::short(h)),
                    None => "No commits yet".into(),
                },
            });
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .gap(px(GAP))
            .px(px(PAD_X))
            .py(px(PAD_Y))
            .bg(p.panel)
            .border_t_1()
            .border_color(p.line)
            .text_size(px(text::BODY))
            .text_color(p.text_dim)
            .whitespace_nowrap()
            .child(div().min_w_0().truncate().text_color(color).child(left))
            .children(head.map(|h| div().flex_none().child(h)))
    }
}
