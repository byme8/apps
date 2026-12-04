use gpui::{ClickEvent, Context, Div, IntoElement, Window, div, prelude::*, px};
use ui_kit_gpui::graph::{HistoryGraph, Scale, Series, history_graph, mini_graph};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::scrollbar::scrollbar;
use ui_kit_gpui::theme::{STRONG, palette, text};
use ui_kit_gpui::widgets::{ValueUnit, big_value, big_value_gap, quiet_button, tip};

use super::list::LIST_WIDTH;
use super::units::{percent, percent_top};
use super::{DeviceKey, WINDOW, figures};
use crate::shell::Shell;

pub const PANE_PAD: f32 = 18.0;
pub const SECTION_GAP: f32 = 12.0;
pub const GRAPH_MIN_HEIGHT: f32 = 240.0;
pub const RATES_MIN_HEIGHT: f32 = 160.0;
pub const CORE_WIDTH: f32 = 120.0;
pub const CORE_HEIGHT: f32 = 60.0;
pub const CORE_GAP: f32 = 6.0;
pub const FIGURE_COLUMNS: usize = 4;
pub const FIGURE_ROW_GAP: f32 = 10.0;
pub const FIGURE_LIVE_SIZE: f32 = 15.0;
pub const FIXED_UNIT_SLOT: f32 = 40.0;
const WIDE_SPAN: u16 = 2;
const SHOW_LOGICAL: &str = "Show logical processors";
const SHOW_OVERALL: &str = "Show overall";

fn graph_key(key: DeviceKey) -> (&'static str, u64) {
    match key {
        DeviceKey::Cpu => ("graph-cpu", 0),
        DeviceKey::Memory => ("graph-memory", 0),
        DeviceKey::Disk(n) => ("graph-disk", u64::from(n)),
        DeviceKey::Adapter(l) => ("graph-adapter", l),
        DeviceKey::Gpu(l) => ("graph-gpu", l),
    }
}

impl Shell {
    pub fn performance(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .child(self.device_list(window, cx).inspect_as("devices"))
            .child(self.detail(window, cx).inspect_as("detail"))
    }

    fn detail(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let p = palette();
        let key = self.perf.selected;
        let m = self.perf.machine.as_ref();
        let model = m.and_then(|m| figures::model(key, m));
        let header = div()
            .flex()
            .items_baseline()
            .justify_between()
            .gap(px(SECTION_GAP))
            .child(
                div()
                    .flex_none()
                    .text_size(px(text::HEADING))
                    .font_weight(STRONG)
                    .text_color(p.text_strong)
                    .child(figures::name(key, m)),
            )
            .children(model.map(|model| {
                div()
                    .min_w_0()
                    .truncate()
                    .text_color(p.text_dim)
                    .child(model)
            }));
        let logical = key == DeviceKey::Cpu && self.settings.logical;
        let toggle = (key == DeviceKey::Cpu).then(|| {
            let label = if logical { SHOW_OVERALL } else { SHOW_LOGICAL };
            div().flex().justify_end().child(
                quiet_button("cpu-graph-mode", label, true)
                    .on_click(cx.listener(|shell, _: &ClickEvent, _, cx| shell.toggle_logical(cx))),
            )
        });
        let (id, n) = graph_key(key);
        let main = match key {
            DeviceKey::Cpu if logical => Some(
                self.core_grid(window)
                    .inspect_as("core charts")
                    .into_any_element(),
            ),
            DeviceKey::Cpu | DeviceKey::Memory | DeviceKey::Gpu(_) => None,
            _ => Some(
                history_graph((id, n), self.graph(key, false), window, cx)
                    .flex_1()
                    .min_h(px(GRAPH_MIN_HEIGHT))
                    .inspect_as("chart")
                    .into_any_element(),
            ),
        };
        let rates = matches!(key, DeviceKey::Disk(_)).then(|| {
            history_graph(("graph-rates", n), self.graph(key, true), window, cx)
                .flex_1()
                .min_h(px(RATES_MIN_HEIGHT))
        });
        let apps = match key {
            DeviceKey::Gpu(l) => self.gpu_sections(l, window, cx),
            DeviceKey::Memory => self.ram_sections(window, cx),
            DeviceKey::Cpu if !logical => self.cpu_sections(window, cx),
            _ => Vec::new(),
        };
        let pane = div()
            .id("detail")
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(px(SECTION_GAP))
            .p(px(PANE_PAD))
            .overflow_y_scroll()
            .track_scroll(&self.perf.detail_scroll)
            .child(header)
            .children(toggle)
            .children(main)
            .children(rates)
            .children(apps)
            .child(self.figure_grid().inspect_as("figures"));
        div()
            .relative()
            .flex()
            .flex_1()
            .min_w_0()
            .child(pane)
            .child(scrollbar("detail-bar", self.perf.detail_scroll.clone()))
    }

    fn core_grid(&self, window: &Window) -> Div {
        let width = f32::from(window.viewport_size().width)
            - ui_kit_gpui::rail::RAIL_WIDTH
            - LIST_WIDTH
            - 2.0 * PANE_PAD;
        let columns = (((width + CORE_GAP) / (CORE_WIDTH + CORE_GAP)).floor() as u16).max(1);
        let cores = self.perf.core_series();
        div().grid().grid_cols(columns).gap(px(CORE_GAP)).children(
            cores.into_iter().enumerate().map(|(i, points)| {
                let current = points.last().map_or(0.0, |p| p.1);
                mini_graph(
                    ("core-graph", i),
                    HistoryGraph {
                        label: format!("CPU {i}, {current:.0} percent").into(),
                        now: self.perf.now,
                        window: WINDOW,
                        scale: Scale::Fixed(100.0),
                        series: vec![Series {
                            name: format!("CPU {i}").into(),
                            points,
                        }],
                        format: percent,
                        top_format: percent_top,
                    },
                )
                .min_w(px(CORE_WIDTH))
                .h(px(CORE_HEIGHT))
            }),
        )
    }

    fn figure_grid(&self) -> Div {
        let p = palette();
        let Some(m) = self.perf.machine.as_ref() else {
            return div();
        };
        let key = self.perf.selected;
        let list = figures::figures(key, self.perf.latest(key), m);
        div()
            .grid()
            .grid_cols(FIGURE_COLUMNS as u16)
            .gap(px(FIGURE_ROW_GAP))
            .children(list.into_iter().enumerate().map(|(i, f)| {
                let value = if f.wide {
                    div()
                        .id(("figure", i))
                        .truncate()
                        .text_size(px(text::ROW_NUMBER))
                        .text_color(p.text)
                        .hoverable_tooltip(tip(f.number.clone()))
                        .child(f.number)
                        .into_any_element()
                } else if f.live {
                    big_value(
                        &format!("{} {}", f.number, f.unit),
                        FIGURE_LIVE_SIZE,
                        text::ROW_UNIT,
                    )
                    .into_any_element()
                } else {
                    ValueUnit {
                        number: f.number.into(),
                        unit: f.unit.into(),
                        number_color: p.text,
                        unit_color: p.text_dim,
                        unit_slot: if f.unit.is_empty() {
                            0.0
                        } else {
                            FIXED_UNIT_SLOT
                        },
                        unit_gap: big_value_gap(FIGURE_LIVE_SIZE),
                    }
                    .into_any_element()
                };
                div()
                    .when(f.wide, |d| d.col_span(WIDE_SPAN))
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_size(px(text::SMALL))
                            .text_color(p.text_dim)
                            .child(f.label),
                    )
                    .child(div().min_w_0().overflow_hidden().child(value))
            }))
    }

    fn toggle_logical(&mut self, cx: &mut Context<Self>) {
        self.settings.logical = !self.settings.logical;
        self.save();
        cx.notify();
    }
}
