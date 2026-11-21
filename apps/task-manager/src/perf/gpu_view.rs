use gpui::{AnyElement, Context, Window};

use super::apps_view::{AppsMetric, note, used_title};
use crate::shell::Shell;

const NO_PROCESS_MEMORY: &str = "Per-application GPU memory is not available: the graphics kernel did not report memory statistics for this adapter.";

impl Shell {
    pub fn gpu_sections(
        &self,
        luid: u64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let apps = self.perf.apps.get(&luid);
        let metric = AppsMetric {
            id: ("graph-gpu-apps", luid).into(),
            title: "Dedicated memory by application",
            label: "Dedicated GPU memory by application",
            unreadable: self.model.totals.gpu_unreadable,
        };
        let mut out = vec![used_title(&metric, apps)];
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
