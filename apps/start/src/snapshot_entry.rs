use std::sync::Arc;

use gpui::AppContext;

use ui_kit_gpui::snapshot_harness::{SCENE_VARIABLE, capture_sized};

use crate::theme::layout;

const ENV_SIZE: (f32, f32) = (960.0, 680.0);

#[test]
fn snapshot_scene() {
    let Ok(name) = std::env::var(SCENE_VARIABLE) else {
        return;
    };
    let shot = match crate::launcher_boot::env_window() {
        Some(path) => capture_sized(&name, ENV_SIZE, Arc::new(()), crate::setup, move |w, cx| {
            crate::env_window::view(path, w, cx)
        }),
        None => capture_sized(
            &name,
            (layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT),
            Arc::new(()),
            crate::setup,
            |w, cx| {
                let store = cx.new(|_| crate::fixture::store());
                crate::launcher_root(store, w, cx)
            },
        ),
    };
    println!("snapshot {}", shot.image.display());
}
