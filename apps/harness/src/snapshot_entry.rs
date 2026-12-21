use std::ffi::OsString;
use std::sync::Arc;

use gpui::{App, AppContext, Entity, Window};
use ui_kit_gpui::snapshot_harness::{SCENE_VARIABLE, scene_from_env_when};

use crate::args::Args;
use crate::console::Console;
use crate::ui::shell::Shell;

const OF_CONSOLE: &str = "console";

fn harness(args: Vec<OsString>, window: &mut Window, cx: &mut App) -> Entity<Shell> {
    let args = Args::parse(args).expect("the scene's arguments");
    crate::root(args, window, cx)
}

#[test]
fn snapshot_scene() {
    let shows_console =
        std::env::var(SCENE_VARIABLE).is_ok_and(|scene| scene.starts_with(OF_CONSOLE));
    let shot = if shows_console {
        scene_from_env_when(
            Arc::new(()),
            crate::setup,
            |args, window, cx| {
                let shell = harness(args, window, cx);
                cx.new(|cx| Console::new(shell, window, cx))
            },
            Console::settled,
        )
    } else {
        scene_from_env_when(Arc::new(()), crate::setup, harness, |shell, _| {
            shell.settled()
        })
    };
    if let Some(shot) = shot {
        println!("snapshot {}", shot.image.display());
    }
}
