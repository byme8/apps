use gpui::{AnyElement, Context, Div, SharedString, Window, canvas, div, prelude::*, px};
use ui_kit_gpui::dialog::{actions, backdrop, confirm_panel, fade_in};
use ui_kit_gpui::select::select_button;
use ui_kit_gpui::text_field;
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::{button, labelled, primary_button};

use super::{NewThread, NewThreadEvent, WIDTH};
use crate::harness::{Harness, HarnessState};

fn why_not(harness: &Harness) -> Option<String> {
    match &harness.state {
        HarnessState::Ready { .. } => None,
        HarnessState::Missing => Some("It was not found on your PATH.".into()),
        HarnessState::TooOld { version, .. } => Some(format!(
            "Version {version} is installed, {} or newer is needed.",
            harness.min_version
        )),
        HarnessState::Unusable { reason, .. } => {
            Some(format!("It did not report its version: {reason}."))
        }
    }
}

impl NewThread {
    fn agent(&self, cx: &mut Context<Self>) -> Div {
        let row = div()
            .flex_none()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(space::ITEM_X))
            .mt(px(space::INSET_PAD));
        let Some(harness) = self.harness() else {
            return row.child(trouble("No agent is ready yet.".into(), cx));
        };
        let anchor = self.anchor.clone();
        let bounds = canvas(
            move |bounds, _, _| anchor.set(Some(bounds)),
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();
        let name = harness.name.clone();
        let select = select_button("new-thread-agent", name.clone(), Some("Agent".into()), true)
            .child(bounds)
            .on_click(cx.listener(|dialog, _, window, cx| dialog.open_harnesses(window, cx)));
        row.child(labelled(select, format!("Agent: {name}")))
            .children(why_not(harness).map(|why| trouble(why.into(), cx)))
    }
}

fn trouble(why: SharedString, cx: &mut Context<NewThread>) -> AnyElement {
    let settings = labelled(
        button("new-thread-settings", "Open Settings", true),
        "Open Settings",
    )
    .on_click(cx.listener(|dialog, _, window, cx| {
        dialog.finish(NewThreadEvent::OpenSettings, window, cx);
    }));
    div()
        .w_full()
        .flex()
        .items_center()
        .gap(px(space::ITEM_X))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_color(palette().danger_text)
                .child(why),
        )
        .child(div().flex_none().child(settings))
        .into_any_element()
}

impl Render for NewThread {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = self.born.elapsed().as_secs_f64();
        let alpha = fade_in(&mut self.opened, true, now, window);
        let ready = self.answer(cx).is_some();
        let cancel = labelled(button("new-thread-cancel", "Cancel", true), "Cancel")
            .on_click(cx.listener(|dialog, _, window, cx| dialog.cancel(window, cx)));
        let fill = palette().accent;
        let start = labelled(
            primary_button("new-thread-start", "Start", fill, ready),
            "Start",
        )
        .when(ready, |start| {
            start.on_click(cx.listener(|dialog, _, window, cx| dialog.start(window, cx)))
        });
        let panel = confirm_panel("new-thread", "New thread")
            .w(px(WIDTH))
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_h_0()
                    .overflow_hidden()
                    .mt(px(space::INSET_PAD))
                    .child(self.list.clone()),
            )
            .child(self.agent(cx))
            .child(actions().child(cancel).child(start));
        let panel = self
            .focus
            .scope_with_default(
                panel,
                cx.listener(|dialog, _, window, cx| dialog.start(window, cx)),
                cx.listener(|dialog, _, window, cx| dialog.cancel(window, cx)),
            )
            .capture_action(cx.listener(|dialog, _: &text_field::Submit, window, cx| {
                cx.stop_propagation();
                dialog.start(window, cx);
            }))
            .capture_action(cx.listener(|dialog, _: &text_field::Cancel, window, cx| {
                cx.stop_propagation();
                dialog.cancel(window, cx);
            }));
        div()
            .absolute()
            .inset_0()
            .child(
                backdrop("new-thread-backdrop", alpha, panel)
                    .on_click(cx.listener(|dialog, _, window, cx| dialog.cancel(window, cx))),
            )
            .children(self.menu.as_ref().map(|(menu, _)| menu.clone()))
    }
}
