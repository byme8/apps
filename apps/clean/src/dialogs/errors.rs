use gpui::{AnyElement, Context, Role, div, prelude::*, px};

use crate::app::{Action, DiskView};
use crate::theme::{self, text};
use ui_kit_gpui::dialog::panel;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::widgets::{button, labelled, quiet_button};

const ERRORS_WIDTH: f32 = 500.0;
const ERRORS_MAX_HEIGHT: f32 = 300.0;

pub(super) fn errors(view: &DiskView, alpha: f32, cx: &mut Context<DiskView>) -> AnyElement {
    let mut list = div()
        .id("error-list")
        .flex()
        .flex_col()
        .gap(px(3.0))
        .max_h(px(ERRORS_MAX_HEIGHT))
        .overflow_y_scroll();
    for e in &view.state.errors {
        list = list.child(div().child(e.clone()));
    }
    let window = panel()
        .w(px(ERRORS_WIDTH))
        .gap(px(10.0))
        .id("errors-window")
        .role(Role::Dialog)
        .aria_label("Errors")
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(text::SECTION))
                        .font_weight(theme::STRONG)
                        .text_color(theme::palette().text_strong)
                        .child("Errors"),
                )
                .child(
                    labelled(quiet_button("errors-close", "Close", true), "Close").on_click(
                        cx.listener(|this, _, _, cx| this.dispatch(Action::ShowErrors(false), cx)),
                    ),
                ),
        )
        .child(list)
        .child(
            div().flex().child(
                labelled(button("errors-clear", "Clear", true), "Clear")
                    .on_click(cx.listener(|this, _, _, cx| this.dispatch(Action::ClearErrors, cx))),
            ),
        );
    div()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .opacity(alpha)
                .child(window.inspect_as("errors-window").layer()),
        )
        .into_any_element()
}
