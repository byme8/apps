use std::ffi::OsString;
use std::sync::Arc;

use ui_kit_gpui::snapshot_harness::{SCENE_VARIABLE, capture_sized};

use crate::fixture;

#[test]
fn snapshot_scene() {
    let Ok(scene) = std::env::var(SCENE_VARIABLE) else {
        return;
    };
    let args = vec![OsString::from("--window"), OsString::from(&scene)];
    let shot = capture_sized(
        &scene,
        fixture::stage_size(&scene),
        Arc::new(()),
        crate::setup,
        move |window, cx| crate::root(args, window, cx),
    );
    println!("snapshot {}", shot.image.display());
}
