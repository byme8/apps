use gpui::{AnyElement, Context, Window, prelude::*, px};
use ui_kit_gpui::graph::{HistoryGraph, Scale, Series, history_graph};

use super::apps_view::{AppsMetric, note, section, used_title};
use super::figures::used_of;
use super::units::bytes_text;
use super::{DeviceKey, WINDOW};
use crate::format::MISSING;
use crate::shell::Shell;

pub const MEMORY_GRAPH_MIN_HEIGHT: f32 = 160.0;
const NO_PROCESS_MEMORY: &str = "Per-application GPU memory is not available: the graphics kernel did not report memory statistics for this adapter.";

fn joined(v: Option<(String, &'static str)>) -> String {
    v.map_or_else(|| MISSING.to_owned(), |(n, u)| format!("{n} {u}"))
}

impl Shell {
    pub fn gpu_sections(
        &self,
        luid: u64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let key = DeviceKey::Gpu(luid);
        let Some(g) = self
            .perf
            .machine
            .as_ref()
            .and_then(|m| m.gpus.iter().find(|g| g.luid == luid))
        else {
            return Vec::new();
        };
        let dedicated = joined(used_of(g.dedicated_used, Some(g.info.dedicated_total)));
        let shared = joined(used_of(g.shared_used, Some(g.info.shared_total)));
        let memory = history_graph(
            ("graph-gpu-memory", luid),
            HistoryGraph {
                label: format!("GPU memory, dedicated {dedicated}, shared {shared}").into(),
                now: self.perf.now,
                window: WINDOW,
                scale: Scale::Fixed((g.info.dedicated_total as f64).max(1.0)),
                series: vec![
                    Series {
                        name: "Dedicated".into(),
                        points: self.perf.series(key, 1),
                    },
                    Series {
                        name: "Shared".into(),
                        points: self.perf.series(key, 2),
                    },
                ],
                format: bytes_text,
                top_format: bytes_text,
            },
            window,
            cx,
        )
        .flex_1()
        .min_h(px(MEMORY_GRAPH_MIN_HEIGHT));
        let figures = format!("Dedicated {dedicated} · Shared {shared}");
        let mut out = vec![
            section("Memory", Some(figures)).into_any_element(),
            memory.into_any_element(),
        ];
        let apps = self.perf.apps.get(&luid);
        let metric = AppsMetric {
            id: ("graph-gpu-apps", luid).into(),
            title: "Dedicated memory by application",
            label: "Dedicated GPU memory by application",
            unreadable: self.model.totals.gpu_unreadable,
        };
        out.push(used_title(&metric, apps));
        if self.perf.gpu_memory_missing {
            out.push(note(NO_PROCESS_MEMORY.into()));
            return out;
        }
        if let Some(apps) = apps {
            self.apps_sections(metric, apps, &mut out, window, cx);
        }
        out
    }
}
