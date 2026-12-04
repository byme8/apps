use gpui::{Context, KeyDownEvent, SharedString, Window, div, prelude::*, px};

use super::DiskView;
use super::keys::*;
use crate::state::{AppState, DevView, Nav, Screen};
use crate::theme::{self, text};
use crate::{chrome, columns, devtools, dialogs, inspector, screens};
use ui_kit_gpui::inspect::{self, InspectExt};

impl Render for DiskView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = self.now();
        if self.state.tick(now) {
            window.request_animation_frame();
        }
        inspect::begin_frame(self.state.dev_view != DevView::Off, cx);
        let font: SharedString = theme::fonts(cx).body.clone();
        let fade = self.state.screen_fade();
        let body = match self.state.current_screen() {
            Screen::Welcome => screens::welcome(self, window, cx),
            Screen::Scanning => screens::scanning(self, window, cx),
            Screen::Results => div()
                .flex()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .child(columns::render(self, window, cx).inspect_as("columns"))
                .child(inspector::render(self, window, cx))
                .into_any_element(),
        };
        ui_kit_gpui::focus::focus_home(div(), &self.focus)
            .id("disk-cleanup")
            .key_context(KEY_CONTEXT)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "tab"
                    && this.focus.is_focused(window)
                    && !this.state.keys_blocked()
                {
                    if event.keystroke.modifiers.shift {
                        window.focus_prev(cx);
                    } else {
                        window.focus_next(cx);
                    }
                    cx.stop_propagation();
                }
            }))
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &Up, _, cx| this.key(cx, |s| s.nav(Nav::Up))))
            .on_action(cx.listener(|this, _: &Down, _, cx| this.key(cx, |s| s.nav(Nav::Down))))
            .on_action(cx.listener(|this, _: &Home, _, cx| this.key(cx, |s| s.nav(Nav::Home))))
            .on_action(cx.listener(|this, _: &End, _, cx| this.key(cx, |s| s.nav(Nav::End))))
            .on_action(cx.listener(|this, _: &First, _, cx| this.key(cx, |s| s.nav(Nav::Home))))
            .on_action(cx.listener(|this, _: &Last, _, cx| this.key(cx, |s| s.nav(Nav::End))))
            .on_action(cx.listener(|this, _: &PageUp, _, cx| this.key(cx, |s| s.nav(Nav::PageUp))))
            .on_action(
                cx.listener(|this, _: &PageDown, _, cx| this.key(cx, |s| s.nav(Nav::PageDown))),
            )
            .on_action(cx.listener(Self::on_right))
            .on_action(cx.listener(Self::on_enter))
            .on_action(cx.listener(|this, _: &Left, _, cx| this.key(cx, AppState::back)))
            .on_action(cx.listener(|this, _: &Backspace, _, cx| this.key(cx, AppState::up_root)))
            .on_action(
                cx.listener(|this, _: &Space, _, cx| this.key(cx, AppState::toggle_mark_focused)),
            )
            .on_action(
                cx.listener(|this, _: &Delete, _, cx| this.key(cx, |s| s.delete_focused(false))),
            )
            .on_action(cx.listener(|this, _: &DeletePermanent, _, cx| {
                this.key(cx, |s| s.delete_focused(true))
            }))
            .on_action(
                cx.listener(|this, _: &CycleSort, _, cx| {
                    this.key(cx, AppState::cycle_sort_focused)
                }),
            )
            .on_action(cx.listener(Self::on_escape))
            .on_action(cx.listener(|this, _: &ToggleDevtools, _, cx| {
                this.key(cx, |s| s.dev_view = s.dev_view.next())
            }))
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme::palette().canvas)
            .font_family(font)
            .text_size(px(text::BODY))
            .text_color(theme::palette().text)
            .child(chrome::top_row(self, window, cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .opacity(fade)
                    .child(body)
                    .inspect_as("body"),
            )
            .child(screens::status_bar(self, window, cx))
            .child(dialogs::render(self, window, cx))
            .child(ui_kit_gpui::chrome::window_edges(window))
            .child(devtools::overlay(self, window, cx))
            .child(ui_kit_gpui::snapshot::probe())
            .inspect_as("window")
    }
}
