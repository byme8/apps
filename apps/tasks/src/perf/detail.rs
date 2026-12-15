use gpui::{Context, Div, IntoElement, Window, div, prelude::*, px};
use ui_kit_gpui::graph::{HistoryGraph, Scale, Series, history_graph, mini_graph};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::scrollbar::scrollbar;
use ui_kit_gpui::theme::{STRONG, palette, space, text};
use ui_kit_gpui::widgets::{Segment, segmented};

use super::apps_view::AppsParts;
use super::units::{percent, percent_top};
use super::{DeviceKey, WINDOW, figures};
use crate::shell::Shell;

pub const PANE_PAD: f32 = space::EDGE;
pub const SECTION_GAP: f32 = 12.0;
pub const GROUP_GAP: f32 = space::DIALOG_PAD;
pub const CHART_GAP: f32 = space::ITEM_Y;
pub const GRAPH_MIN_HEIGHT: f32 = 144.0;
pub const RATES_MIN_HEIGHT: f32 = 120.0;
pub const SHORT_VIEWPORT: f32 = 520.0;
pub const GRAPH_MIN_HEIGHT_SHORT: f32 = 104.0;
pub const RATES_MIN_HEIGHT_SHORT: f32 = 96.0;
pub const CORE_WIDTH: f32 = 120.0;
pub const CORE_HEIGHT: f32 = 60.0;
pub const CORE_GAP: f32 = 6.0;
const CPU_MODES: [&str; 2] = ["Overall", "Logical"];

pub struct ChartMins {
    pub graph: f32,
    pub rates: f32,
}

pub fn chart_min_heights(window: &Window) -> ChartMins {
    if f32::from(window.viewport_size().height) < SHORT_VIEWPORT {
        ChartMins {
            graph: GRAPH_MIN_HEIGHT_SHORT,
            rates: RATES_MIN_HEIGHT_SHORT,
        }
    } else {
        ChartMins {
            graph: GRAPH_MIN_HEIGHT,
            rates: RATES_MIN_HEIGHT,
        }
    }
}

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
        let logical = key == DeviceKey::Cpu && self.settings.logical;
        let toggle = (key == DeviceKey::Cpu).then(|| {
            let shell = cx.weak_entity();
            segmented(
                "cpu-graph-mode",
                CPU_MODES.map(Segment::new),
                usize::from(logical),
                move |i, _, cx| {
                    shell
                        .update(cx, |shell, cx| {
                            if (i == 1) != shell.settings.logical {
                                shell.toggle_logical(cx);
                            }
                        })
                        .ok();
                },
            )
        });
        let header = div()
            .flex()
            .items_center()
            .gap(px(SECTION_GAP))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_size(px(text::HEADING))
                            .font_weight(STRONG)
                            .text_color(p.text_strong)
                            .child(figures::name(key, m)),
                    )
                    .children(model.map(|model| {
                        div()
                            .min_w_0()
                            .truncate()
                            .text_size(px(text::SMALL))
                            .text_color(p.text_dim)
                            .child(model)
                    })),
            )
            .children(toggle);
        let (id, n) = graph_key(key);
        let mins = chart_min_heights(window);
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
                    .min_h(px(mins.graph))
                    .inspect_as("chart")
                    .into_any_element(),
            ),
        };
        let rates = matches!(key, DeviceKey::Disk(_)).then(|| {
            history_graph(("graph-rates", n), self.graph(key, true), window, cx)
                .flex_1()
                .min_h(px(mins.rates))
        });
        let apps = match key {
            DeviceKey::Gpu(l) => self.gpu_sections(l, window, cx),
            DeviceKey::Memory => self.ram_sections(window, cx),
            DeviceKey::Cpu if !logical => self.cpu_sections(window, cx),
            _ => AppsParts::default(),
        };
        let live = self.figure_grid(true, window);
        let fixed = self.figure_grid(false, window);
        let charts = div()
            .flex()
            .flex_col()
            .flex_1()
            .gap(px(CHART_GAP))
            .children(main)
            .children(rates)
            .children(apps.top)
            .children(apps.below);
        let pane = div()
            .id("detail")
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(px(GROUP_GAP))
            .p(px(PANE_PAD))
            .overflow_y_scroll()
            .track_scroll(&self.perf.detail_scroll)
            .child(header)
            .child(charts)
            .children(live.map(|g| g.inspect_as("live figures")))
            .children(fixed.map(|g| g.inspect_as("fixed figures")));
        div()
            .relative()
            .flex()
            .flex_1()
            .min_w_0()
            .child(pane)
            .child(scrollbar("detail-bar", self.perf.detail_scroll.clone()))
    }

    fn core_grid(&self, window: &Window) -> Div {
        let width = self.detail_width(window);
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

    fn toggle_logical(&mut self, cx: &mut Context<Self>) {
        self.settings.logical = !self.settings.logical;
        self.save();
        cx.notify();
    }
}
