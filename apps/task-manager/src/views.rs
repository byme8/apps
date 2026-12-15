use gpui::{AnyElement, Context, Div, IntoElement, Stateful, Window, div, prelude::*, px};
use ui_kit_gpui::chrome;
use ui_kit_gpui::glyph;
use ui_kit_gpui::icons;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::motion::ease;
use ui_kit_gpui::rail::{RAIL_WIDTH, rail, rail_item};
use ui_kit_gpui::theme::{palette, space, text};

use crate::settings::View;
use crate::shell::Shell;
use crate::theme::layout;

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

    pub fn sidebar(&self, cx: &mut Context<Self>) -> Div {
        let colors = palette();
        let mark = chrome::top_row("sidebar-top", &self.title)
            .w(px(RAIL_WIDTH))
            .when(!chrome::has_traffic_lights(), |row| {
                row.child(
                    chrome::sidebar_cell(RAIL_WIDTH)
                        .border_r_1()
                        .border_color(colors.line)
                        .justify_center()
                        .child(icons::glyph(
                            glyph::CHART_LINE,
                            text::ICON,
                            colors.accent,
                            cx,
                        )),
                )
            });
        div()
            .flex()
            .flex_col()
            .flex_none()
            .h_full()
            .child(mark)
            .child(self.nav_rail(cx).flex_1().min_h_0())
    }

    pub fn content_top(&self, window: &Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let (page, lead_min) = if self.performance_shown() {
            ("Performance", layout::PERFORMANCE_LEAD_MIN)
        } else {
            ("Processes", layout::PROCESSES_LEAD_MIN)
        };
        let compact = f32::from(window.viewport_size().width) < layout::TITLE_COMPACT_WIDTH;
        let crumbs: &[&str] = if compact {
            &[page]
        } else {
            &["Task Manager", page]
        };
        let actions = div()
            .id("title-actions")
            .flex()
            .min_w_0()
            .items_center()
            .gap(px(space::ITEM_X))
            .child(self.elevation_widget(compact, cx))
            .when(!self.performance_shown(), |c| {
                c.child(self.filter_field(cx))
                    .child(self.new_group_button(cx))
            })
            .child(self.speed_button(cx));
        chrome::content_top_floored(
            "content-top",
            &self.title,
            window,
            RAIL_WIDTH,
            lead_min,
            chrome::breadcrumb(crumbs),
            actions,
        )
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
            self.performance(window, cx)
                .inspect_as("performance")
                .into_any_element()
        } else {
            self.table(window, cx)
                .inspect_as("process table")
                .into_any_element()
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
