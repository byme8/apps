use gpui::{Context, Div, Stateful, Window, div, prelude::*, px};
use ui_kit_gpui::scrollbar::scrollbar;
use ui_kit_gpui::theme::{radius, space};

use super::asked::{self, Ask, Open};
use super::{Answering, Parts, RequestPanel, Requests, View, choices, permission};
use crate::thread::Thread;
use crate::ui::pane::Pane;
use crate::ui::pane::composer::surface::upper_panel;

const MOST_OF_PANE: f32 = 0.45;
const HEAD_GAP: f32 = 2.0;
const ACTIONS_ABOVE: f32 = 10.0;
const BARE_BELOW: f32 = 8.0;
const QUESTION_PAD: f32 = 25.0;

pub fn side_pad(ask: &Ask) -> f32 {
    match ask {
        Ask::Permission(_) => space::INSET_PAD,
        Ask::Questions(_) => QUESTION_PAD,
    }
}

impl Requests {
    pub fn render(
        &self,
        thread: &Thread,
        window: &Window,
        cx: &mut Context<Pane>,
    ) -> Option<RequestPanel> {
        let field = self.answer_field();
        let is_typing = field.is_some_and(|field| field.read(cx).is_focused(window));
        let requested = asked::of(thread);
        let view = self.view()?;
        let open = requested.iter().find(|open| open.id() == view.id)?;
        let at = view.questions().map_or(0, |questions| questions.at);
        let head = self.head(open, at, cx);
        let shown = (!self.folded)
            .then(|| parts(view, open, at, is_typing, cx))
            .flatten();
        let pad = side_pad(&open.ask);
        let panel = upper_panel()
            .pb(px(radius::COMPOSER))
            .child(head)
            .when_some(shown, |d, (body, actions)| {
                let is_bare = actions.is_none();
                let body = self.scrolled(body.px(px(pad)));
                d.child(body.when(is_bare, |body| body.mb(px(BARE_BELOW))))
                    .children(actions.map(|actions| {
                        actions
                            .flex_none()
                            .w_full()
                            .min_w_0()
                            .flex()
                            .flex_wrap()
                            .justify_end()
                            .gap(px(space::ITEM_X))
                            .px(px(space::INSET_PAD))
                            .pt(px(ACTIONS_ABOVE))
                            .pb(px(space::INSET_PAD))
                    }))
            })
            .into_any_element();
        let field = self.answer_field().cloned();
        let answering = field.zip(open.step(at)).map(|(field, step)| Answering {
            field,
            action: if step.is_last {
                "Submit"
            } else {
                "Next question"
            },
            ready: step.is_ready,
            goes_back: at > 0,
        });
        Some(RequestPanel {
            panel,
            answering,
            is_unfolded: !self.folded,
        })
    }

    fn scrolled(&self, body: Stateful<Div>) -> Div {
        let room = self.room.get();
        div()
            .relative()
            .w_full()
            .min_h_0()
            .flex()
            .flex_col()
            .flex_initial()
            .when(room > px(0.0), |d| d.max_h(room * MOST_OF_PANE))
            .child(
                body.w_full()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .flex_initial()
                    .pt(px(HEAD_GAP))
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll),
            )
            .child(scrollbar("request-scrollbar", self.scroll.clone()))
    }
}

fn parts(
    view: &View,
    open: &Open,
    at: usize,
    is_typing: bool,
    cx: &mut Context<Pane>,
) -> Option<(Stateful<Div>, Option<Div>)> {
    match (&view.parts, &open.ask) {
        (Parts::Permission(body), Ask::Permission(asked)) => {
            let body = permission::body(view.id, body, open.tool, cx);
            Some((body, Some(permission::actions(asked, cx))))
        }
        (Parts::Questions(_), Ask::Questions(_)) => {
            let body = match open.step(at) {
                Some(step) => choices::body(view.id, at, &step, is_typing, cx),
                None => div().id("no-questions"),
            };
            Some((body, None))
        }
        _ => None,
    }
}
