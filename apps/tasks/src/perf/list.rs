use gpui::{
    ClickEvent, Context, Div, IntoElement, Rgba, Role, Stateful, Window, div, prelude::*, px,
};
use ui_kit_gpui::graph::{HistoryGraph, Scale, Series, mini_graph};
use ui_kit_gpui::scrollbar::scrollbar;
use ui_kit_gpui::selection::BLURRED_SELECT;
use ui_kit_gpui::theme::{self, STRONG, palette, radius, text};

use super::units::{bits_text, percent, percent_top, rate_text};
use super::{DeviceKey, WINDOW, figures};
use crate::shell::Shell;
use crate::theme::layout::PERF_NARROW_WIDTH;

pub const LIST_WIDTH: f32 = 260.0;
pub const LIST_WIDTH_NARROW: f32 = 180.0;
pub const ENTRY_HEIGHT: f32 = 64.0;
pub const ENTRY_HEIGHT_NARROW: f32 = 48.0;
pub const ENTRY_PAD_X: f32 = 10.0;
pub const ENTRY_PAD_Y: f32 = 8.0;
pub const ENTRY_PAD_Y_NARROW: f32 = 4.0;
pub const LIST_PAD: f32 = 6.0;
pub const LIST_GAP: f32 = 2.0;
pub const MINI_WIDTH: f32 = 72.0;
pub const MINI_HEIGHT: f32 = 36.0;
pub const RATE_FLOOR_BITS: f64 = 1000.0;
pub const RATE_FLOOR_BYTES: f64 = 1024.0;

pub fn narrow(window: &Window) -> bool {
    f32::from(window.viewport_size().width) < PERF_NARROW_WIDTH
}

pub fn list_width(window: &Window) -> f32 {
    if narrow(window) {
        LIST_WIDTH_NARROW
    } else {
        LIST_WIDTH
    }
}

pub fn select_fill(focused: bool) -> Rgba {
    let strength = if focused { 1.0 } else { BLURRED_SELECT };
    theme::tint(palette().select, strength)
}

impl Shell {
    pub fn graph(&self, key: DeviceKey, rates: bool) -> HistoryGraph {
        let m = self.perf.machine.as_ref();
        let name = figures::name(key, m);
        let latest = self.perf.latest(key);
        let series = |slot: usize, label: &str| Series {
            name: label.to_owned().into(),
            points: self.perf.series(key, slot),
        };
        type Format = fn(f64) -> String;
        let (scale, list, format, top_format): (Scale, Vec<Series>, Format, Format) =
            match (key, rates) {
                (DeviceKey::Adapter(_), _) => (
                    Scale::Auto {
                        base: 1000.0,
                        floor: RATE_FLOOR_BITS,
                    },
                    vec![series(0, "Send"), series(1, "Receive")],
                    bits_text,
                    bits_text,
                ),
                (DeviceKey::Disk(_), true) => (
                    Scale::Auto {
                        base: 1024.0,
                        floor: RATE_FLOOR_BYTES,
                    },
                    vec![series(1, "Read"), series(2, "Write")],
                    rate_text,
                    rate_text,
                ),
                _ => (
                    Scale::Fixed(100.0),
                    vec![series(0, "Utilisation")],
                    percent,
                    percent_top,
                ),
            };
        let current = match (latest, &list[..]) {
            (Some(_), [a, b]) => {
                let last = |s: &Series| s.points.last().map_or(0.0, |p| p.1);
                format!(
                    "{} {}, {} {}",
                    a.name,
                    format(last(a)),
                    b.name,
                    format(last(b))
                )
            }
            (Some(v), _) => format!("{:.0} percent", v[0]),
            (None, _) => "no reading".into(),
        };
        HistoryGraph {
            label: format!("{name}, {current}").into(),
            now: self.perf.now,
            window: WINDOW,
            scale,
            series: list,
            format,
            top_format,
        }
    }

    pub fn device_list(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let p = palette();
        let fill = select_fill(self.focus.is_focused(window));
        let narrow = narrow(window);
        let entries = div()
            .id("devices")
            .role(Role::List)
            .aria_label("Devices")
            .flex()
            .flex_col()
            .gap(px(LIST_GAP))
            .size_full()
            .p(px(LIST_PAD))
            .overflow_y_scroll()
            .track_scroll(&self.perf.scroll)
            .children(
                self.perf
                    .devices
                    .iter()
                    .enumerate()
                    .map(|(i, &key)| self.device_entry(i, key, fill, narrow, cx)),
            );
        div()
            .relative()
            .flex_none()
            .w(px(list_width(window)))
            .h_full()
            .bg(p.sidebar)
            .border_r_1()
            .border_color(p.line)
            .child(entries)
            .child(scrollbar("devices-bar", self.perf.scroll.clone()))
    }

    fn device_entry(
        &self,
        i: usize,
        key: DeviceKey,
        fill: Rgba,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let p = palette();
        let m = self.perf.machine.as_ref();
        let name = figures::name(key, m);
        let line = figures::line(key, self.perf.latest(key), m);
        let selected = self.perf.selected == key;
        let entry = div()
            .id(("device", i))
            .role(Role::ListItem)
            .aria_label(format!("{name}, {line}"))
            .aria_selected(selected)
            .flex_none()
            .flex()
            .items_center()
            .gap(px(ENTRY_PAD_X))
            .h(px(if narrow {
                ENTRY_HEIGHT_NARROW
            } else {
                ENTRY_HEIGHT
            }))
            .px(px(ENTRY_PAD_X))
            .py(px(if narrow {
                ENTRY_PAD_Y_NARROW
            } else {
                ENTRY_PAD_Y
            }))
            .rounded(px(radius::ROW))
            .cursor_pointer()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .truncate()
                            .text_size(px(text::BODY))
                            .font_weight(STRONG)
                            .text_color(p.text_strong)
                            .child(name),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(px(text::SMALL))
                            .text_color(p.text_dim)
                            .child(line),
                    ),
            )
            .when(!narrow, |d| {
                d.child(
                    mini_graph(("device-graph", i), self.graph(key, false))
                        .flex_none()
                        .w(px(MINI_WIDTH))
                        .h(px(MINI_HEIGHT)),
                )
            })
            .on_click(cx.listener(move |shell, _: &ClickEvent, window, cx| {
                shell.perf.select(key);
                shell.focus_table(window, cx);
            }));
        if selected {
            entry.bg(fill)
        } else {
            entry.hover(move |s| s.bg(p.control_hover))
        }
    }
}
