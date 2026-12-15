use std::sync::Arc;

use ui_kit_gpui::snapshot_harness::scene_from_env;

#[test]
fn snapshot_scene() {
    if let Some(shot) = scene_from_env(Arc::new(()), crate::setup, crate::root) {
        println!("snapshot {}", shot.image.display());
    }
}
