use gpui::{
    AnyElement, Context, Div, ElementId, MouseButton, MouseDownEvent, Window, div, prelude::*, px,
};
use ui_kit_gpui::graph::Scale;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::stacked::{Band, StackedGraph, stacked_graph_titled};
use ui_kit_gpui::theme::{STRONG, palette, text};

use super::apps::Apps;
use super::detail::{SECTION_GAP, chart_min_heights};
use super::legend::band_color;
use super::units::Unit;
use super::{FULL, WINDOW};
use crate::format;
use crate::shell::Shell;

pub const APPS_FLOOR: f64 = 64.0 * 1024.0 * 1024.0;
const SHOWN_IN_OTHER: usize = 3;

pub struct AppsMetric {
    pub id: ElementId,
    pub title: &'static str,
    pub label: &'static str,
    pub measure: &'static str,
    pub unreadable: usize,
}

#[derive(Default)]
pub struct AppsParts {
    pub top: Vec<AnyElement>,
    pub below: Vec<AnyElement>,
}

impl AppsParts {
    pub fn titled(title: AnyElement) -> Self {
        Self {
            top: vec![title],
            below: Vec::new(),
        }
    }
}

pub fn section(title: &'static str, figures: Option<String>) -> Div {
    let p = palette();
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(SECTION_GAP))
        .child(
            div()
                .flex_none()
                .text_size(px(text::SECTION))
                .font_weight(STRONG)
                .text_color(p.text_strong)
                .child(title),
        )
        .children(figures.map(|f| {
            div()
                .min_w_0()
                .truncate()
                .text_size(px(text::SMALL))
                .text_color(p.text_dim)
                .child(f)
        }))
}

pub fn note(content: String) -> AnyElement {
    div()
        .text_size(px(text::SMALL))
        .text_color(palette().text_dim)
        .child(content)
        .into_any_element()
}

fn used_text(apps: &Apps) -> String {
    format!("{} used by processes", apps.unit.raw_text(apps.used))
}

pub fn used_title(metric: &AppsMetric, apps: Option<&Apps>) -> AnyElement {
    section(metric.title, apps.map(used_text)).into_any_element()
}

impl Shell {
    pub fn apps_sections(
        &self,
        metric: AppsMetric,
        apps: &Apps,
        out: &mut AppsParts,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let probed = self.apps_chart(&metric, apps, &mut out.top, window, cx);
        out.below.push(
            self.apps_legend(apps, metric.measure, probed, window, cx)
                .into_any_element(),
        );
        if let Some(n) = self.unreadable_note(metric.unreadable) {
            out.below.push(note(n));
        }
    }

    fn apps_chart(
        &self,
        metric: &AppsMetric,
        apps: &Apps,
        out: &mut Vec<AnyElement>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<usize> {
        let series = apps.series();
        let value = |b: usize, sample: usize| series[b].values.get(sample).copied().unwrap_or(0.0);
        let describe = |band: Option<usize>, sample: usize| -> String {
            let Some(b) = band.filter(|&b| b < series.len()) else {
                let total: f64 = (0..series.len()).map(|b| value(b, sample)).sum();
                return format!("Total {}", apps.unit.text(total));
            };
            let size = apps.unit.text(value(b, sample));
            if series[b].other {
                let list = apps.other_at(sample);
                let top: Vec<&str> = list
                    .iter()
                    .take(SHOWN_IN_OTHER)
                    .map(|a| a.0.as_ref())
                    .collect();
                format!("Other · {} apps · {size} · {}", list.len(), top.join(", "))
            } else {
                let (_, count) = apps.at(sample, &series[b].name);
                format!("{} · {} · {size}", series[b].name, format::count(count))
            }
        };
        let bands = series
            .iter()
            .map(|s| Band {
                name: s.name.clone(),
                color: band_color(s.slot, s.other),
                values: s.values.clone(),
            })
            .collect();
        let label = format!(
            "{}, {} applications, {} used",
            metric.label,
            apps.now.len(),
            apps.unit.raw_text(apps.used)
        );
        let scale = match apps.unit {
            Unit::Bytes => Scale::Auto {
                base: 1024.0,
                floor: APPS_FLOOR,
            },
            Unit::Percent => Scale::Fixed(FULL),
        };
        let caption = format!("{} · {}", metric.title, used_text(apps));
        let (graph, probe) = stacked_graph_titled(
            metric.id.clone(),
            Some(caption.into()),
            StackedGraph {
                label: label.into(),
                now: self.perf.now,
                window: WINDOW,
                scale,
                times: apps.times(),
                bands,
                highlight: self
                    .perf
                    .legend_hover
                    .as_ref()
                    .and_then(|k| series.iter().position(|s| s.key() == *k)),
                describe: &describe,
                top_format: apps.unit.top_format(),
            },
            window,
            cx,
        );
        let pointed = probe
            .as_ref()
            .and_then(|p| p.band)
            .and_then(|b| series.get(b))
            .map(|s| s.key());
        out.push(
            graph
                .debug_selector(|| "apps-chart".into())
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |shell, e: &MouseDownEvent, window, cx| {
                        if let Some(band) = pointed.clone() {
                            cx.stop_propagation();
                            shell.open_app_menu(band, e.position, window, cx);
                        }
                    }),
                )
                .flex_1()
                .min_h(px(chart_min_heights(window).graph))
                .inspect_as("apps chart")
                .into_any_element(),
        );
        probe.and_then(|p| p.band)
    }

    pub fn ram_sections(&self, window: &mut Window, cx: &mut Context<Self>) -> AppsParts {
        let apps = &self.perf.ram_apps;
        let metric = AppsMetric {
            id: "graph-ram-apps".into(),
            title: "By application",
            label: "Private working set by application",
            measure: "Memory",
            unreadable: apps.unreadable,
        };
        let mut out = AppsParts::default();
        self.apps_sections(metric, apps, &mut out, window, cx);
        out
    }

    pub fn cpu_sections(&self, window: &mut Window, cx: &mut Context<Self>) -> AppsParts {
        let apps = &self.perf.cpu_apps;
        let metric = AppsMetric {
            id: "graph-cpu-apps".into(),
            title: "By application",
            label: "CPU usage by application",
            measure: "CPU",
            unreadable: apps.unreadable,
        };
        let mut out = AppsParts::default();
        self.apps_sections(metric, apps, &mut out, window, cx);
        out
    }
}
