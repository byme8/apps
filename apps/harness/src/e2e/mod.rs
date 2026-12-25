mod agents;
mod app;
mod conversation;
#[cfg(target_os = "macos")]
mod dock;
mod fixture;
mod folding;
mod hand;
mod idle;
mod interface;
mod layout;
mod message;
mod model_picker;
mod pickers;
mod quit;
mod requests;
mod steps;
mod threads;

use std::sync::Once;

use ui_kit_gpui::{inspect, snapshot};

#[cfg(not(debug_assertions))]
compile_error!("e2e tests need a debug build: gpui's debug_selector is a no-op in release");

const APPEARANCE: &str = "A_APPEARANCE";
const OF_THE_USER: [&str; 4] = [
    "HARNESS_DEV_PROMPT",
    "HARNESS_IDLE_SECONDS",
    inspect::DevView::VARIABLE,
    inspect::REPORT_VARIABLE,
];

fn isolate() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        // SAFETY: every end-to-end test calls this before it touches gpui, and `call_once` blocks
        // the other callers until the environment is set, so none of them reads it meanwhile.
        unsafe {
            std::env::set_var(APPEARANCE, "light");
            for name in OF_THE_USER {
                std::env::remove_var(name);
            }
        }
        snapshot::enable_for_harness();
    });
}
