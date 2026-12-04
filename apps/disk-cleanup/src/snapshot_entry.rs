use std::ffi::OsString;
use std::sync::Arc;

use gpui::{AnyView, App, AppContext, Context, Entity, IntoElement, Render, Window};
use ui_kit_gpui::snapshot_harness::scene_from_env;

use crate::{Launch, disk_view, quick_fixes_view};

struct SceneRoot(AnyView);

impl Render for SceneRoot {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.0.clone()
    }
}

fn root(args: Vec<OsString>, window: &mut Window, cx: &mut App) -> Entity<SceneRoot> {
    let launch = Launch::from_args(args);
    let view: AnyView = if launch.quick_fixes {
        quick_fixes_view(window, cx).into()
    } else {
        disk_view(launch, window, cx).into()
    };
    cx.new(|_| SceneRoot(view))
}

#[test]
fn snapshot_scene() {
    if let Some(shot) = scene_from_env(Arc::new(()), crate::setup, root) {
        println!("snapshot {}", shot.image.display());
    }
}
