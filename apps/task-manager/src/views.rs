use gpui::{AnyElement, Context, Div, IntoElement, Stateful, Window, div, prelude::*};
use ui_kit_gpui::glyph;
use ui_kit_gpui::motion::ease;
use ui_kit_gpui::rail::{rail, rail_item};

use crate::settings::View;
use crate::shell::Shell;

pub const VIEW_FADE: f64 = 0.24;

impl Shell {
    pub fn performance_shown(&self) -> bool {
        self.settings.view == View::Performance
    }

    pub fn show_view(&mut self, view: View, window: &mut Window, cx: &mut Context<Self>) {
        if self.modal_open() {
            return;
        }
        if self.settings.view != view {
            self.settings.view = view;
            self.view_changed = self.clock();
            self.menu = None;
            self.save();
        }
        self.focus_table(window, cx);
    }

    pub fn nav_rail(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let performance = self.performance_shown();
        rail("views", "Views")
            .child(
                rail_item(
                    "view-processes",
                    glyph::LIST,
                    "Processes",
                    "Ctrl+1",
                    !performance,
                )
                .on_click(
                    cx.listener(|shell, _, window, cx| {
                        shell.show_view(View::Processes, window, cx)
                    }),
                ),
            )
            .child(
                rail_item(
                    "view-performance",
                    glyph::CHART_LINE,
                    "Performance",
                    "Ctrl+2",
                    performance,
                )
                .on_click(cx.listener(|shell, _, window, cx| {
                    shell.show_view(View::Performance, window, cx)
                })),
            )
    }

    pub fn view_body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let fade = ease(self.clock() - self.view_changed, VIEW_FADE);
        if fade < 1.0 {
            window.request_animation_frame();
        }
        let body = if self.performance_shown() {
            self.performance(window, cx).into_any_element()
        } else {
            self.table(window, cx).into_any_element()
        };
        div()
            .flex()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .opacity(fade)
            .child(body)
            .into_any_element()
    }
}
