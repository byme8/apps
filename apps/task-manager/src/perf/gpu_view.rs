use gpui::{Context, Window};

use super::apps_view::{AppsMetric, AppsParts, note, used_title};
use crate::shell::Shell;

const NO_PROCESS_MEMORY: &str = "Per-application GPU memory is not available: the graphics kernel did not report memory statistics for this adapter.";

impl Shell {
    pub fn gpu_sections(
        &self,
        luid: u64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AppsParts {
        let apps = self.perf.apps.get(&luid);
        let metric = AppsMetric {
            id: ("graph-gpu-apps", luid).into(),
            title: "Dedicated memory by application",
            label: "Dedicated GPU memory by application",
            measure: "Memory",
            unreadable: self.model.totals.gpu_unreadable,
        };
        match apps {
            Some(apps) if !self.perf.gpu_memory_missing => {
                let mut out = AppsParts::default();
                self.apps_sections(metric, apps, &mut out, window, cx);
                out
            }
            _ => {
                let mut out = AppsParts::titled(used_title(&metric, apps));
                if self.perf.gpu_memory_missing {
                    out.top.push(note(NO_PROCESS_MEMORY.into()));
                }
                out
            }
        }
    }
}
