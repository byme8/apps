use std::sync::Once;
use std::time::Duration;

use crate::state::DevView;
use ui_kit_gpui::inspect;

mod batch;
mod delete;
mod fake_ops;
mod fixture;
mod harness;
mod marking;
mod navigation;
mod probe;
mod race;
mod snapshot;
mod sorting;
mod status_bar;

const KB: u64 = 1024;
const MB: u64 = 1024 * KB;
const LOG_FILES: usize = 60;
const WINDOW: (f32, f32) = (1000.0, 600.0);
const PAGE_ROWS: usize = 18;
const CALL_TIMEOUT: Duration = Duration::from_secs(10);
const BAR_MARGIN: Duration = Duration::from_millis(50);
const COLUMNS_OPEN: Duration = Duration::from_secs(2);
const CMD: &str = if cfg!(target_os = "macos") {
    "cmd"
} else {
    "ctrl"
};

#[cfg(not(debug_assertions))]
compile_error!("e2e tests need a debug build: gpui's debug_selector is a no-op in release");

fn isolate_from_shell() {
    static ONCE: Once = Once::new();
    // SAFETY: every e2e test calls this before it touches gpui, and `call_once` blocks the other
    // callers until the removal is done, so no platform code reads the environment concurrently.
    // On Windows `remove_var` is always sound.
    ONCE.call_once(|| unsafe {
        std::env::remove_var(inspect::REPORT_VARIABLE);
        std::env::remove_var(DevView::VARIABLE);
    });
}
