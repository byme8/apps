use gpui::{Context, Div, MouseButton, div, prelude::*, px};
use ui_kit_gpui::theme::{self, palette, radius, space, stroke, text};
use ui_kit_gpui::widgets::{icon_button, labelled, tip, tip_above};
use ui_kit_gpui::{glyph, icons};

use super::asked::{Ask, Open};
use super::panel::side_pad;
use super::{Requests, permission};
use crate::ui::pane::Pane;
use crate::ui::pressable::pressable;

const ABOVE: f32 = 4.0;
const HEIGHT: f32 = 40.0;
const LINE: f32 = 20.0;
const HOVER_ALPHA: f32 = 0.04;
const GLYPH_SIZE: f32 = 16.0;
const CHEVRON_SIZE: f32 = 14.0;
const END: f32 = 24.0;
const ENDS_OUT: f32 = 5.0;
const DECLINE: &str = "Decline";
const CARET_LEFT: char = '\u{E138}';
const CARET_RIGHT: char = '\u{E13A}';

struct Told {
    name: String,
    request: String,
    of: Option<String>,
}

fn told(open: &Open, at: usize) -> Told {
    match open.ask {
        Ask::Permission(_) => {
            let question = permission::question(open.tool);
            let request = format!("{question} {}", open.tool.title);
            Told {
                name: "Permission".into(),
                request: request.trim_end().replace('\n', " "),
                of: None,
            }
        }
        Ask::Questions(asking) => {
            let question = asking.questions.get(at);
            let header = question.map_or("", |question| question.header.trim());
            let name = if header.is_empty() {
                "Question"
            } else {
                header
            };
            let total = asking.questions.len();
            Told {
                name: name.to_string(),
                request: question.map_or_else(String::new, |q| q.text.replace('\n', " ")),
                of: (total > 1).then(|| format!("{}/{total}", at + 1)),
            }
        }
    }
}

fn ends(chevron: Div, request: u64, cx: &mut Context<Pane>) -> Div {
    let decline = icon_button(("decline", request), glyph::X, None, true).size(px(END));
    let decline = labelled(tip_above(decline, DECLINE), DECLINE)
        .on_click(cx.listener(move |pane, _, _, cx| pane.decline(request, cx)));
    div()
        .flex()
        .flex_none()
        .items_center()
        .mr(px(-ENDS_OUT))
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(END))
                .child(chevron),
        )
        .child(
            div()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(decline),
        )
}

impl Requests {
    pub(super) fn head(
        &self,
        open: &Open,
        at: usize,
        cx: &mut Context<Pane>,
    ) -> impl IntoElement + use<> {
        let p = palette();
        let Told { name, request, of } = told(open, at);
        let label = format!("{name}: {request}");
        let name = div().flex_shrink(1.0).min_w_0().truncate().child(name);
        let (mark, name) = match open.ask {
            Ask::Permission(_) => (
                Some(icons::glyph(glyph::SHIELD, GLYPH_SIZE, p.modified, cx)),
                name.text_size(px(text::READING))
                    .font_weight(theme::MEDIUM)
                    .text_color(p.text),
            ),
            Ask::Questions(_) => (None, name.text_color(p.text_dim)),
        };
        let caret = if self.folded {
            CARET_RIGHT
        } else {
            glyph::CARET_DOWN
        };
        let chevron = icons::glyph(caret, CHEVRON_SIZE, p.icon, cx);
        let hovered = theme::tint(p.text, HOVER_ALPHA);
        let summary = div()
            .flex_1()
            .min_w_0()
            .truncate()
            .text_color(p.text)
            .when(self.folded, |d| d.child(request));
        let row = div()
            .id("request-head")
            .flex_none()
            .w_full()
            .min_w_0()
            .h(px(HEIGHT))
            .pt(px(ABOVE))
            .px(px(side_pad(&open.ask) - stroke::HAIRLINE))
            .flex()
            .items_center()
            .gap(px(space::ITEM_X))
            .rounded_t(px(radius::COMPOSER - stroke::HAIRLINE))
            .text_size(px(text::SMALL))
            .line_height(px(LINE))
            .hover(move |s| s.bg(hovered))
            .children(mark)
            .child(name)
            .child(summary)
            .children(of.map(|of| {
                div()
                    .flex_none()
                    .text_size(px(text::SMALL))
                    .text_color(p.text_dim)
                    .child(of)
            }))
            .children(self.pager(cx))
            .child(match open.ask {
                Ask::Permission(_) => chevron,
                Ask::Questions(_) => ends(chevron, open.id(), cx),
            });
        pressable(row, label)
            .aria_expanded(!self.folded)
            .on_click(cx.listener(|pane, _, _, cx| pane.toggle_request(cx)))
    }

    fn pager(&self, cx: &mut Context<Pane>) -> Option<Div> {
        let total = self.views.len();
        let at = self.shown_at().filter(|_| total > 1)?;
        let arrow = |forward: bool, enabled: bool| {
            let (id, name, caret) = if forward {
                ("next-request", "Next request", CARET_RIGHT)
            } else {
                ("previous-request", "Previous request", CARET_LEFT)
            };
            labelled(icon_button(id, caret, None, enabled), name)
                .tooltip(tip(name))
                .when(enabled, |b| {
                    b.on_click(cx.listener(move |pane, _, _, cx| pane.step_request(forward, cx)))
                })
        };
        let previous = arrow(false, at > 0);
        let next = arrow(true, at + 1 < total);
        Some(
            div()
                .flex()
                .flex_none()
                .items_center()
                .text_size(px(text::SMALL))
                .text_color(palette().text_dim)
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(previous)
                .child(format!("Request {} of {total}", at + 1))
                .child(next),
        )
    }
}
