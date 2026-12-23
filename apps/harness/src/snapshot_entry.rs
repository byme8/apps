use std::ffi::OsString;
use std::sync::Arc;

use gpui::{App, AppContext, Entity, Window};
use ui_kit_gpui::snapshot_harness::{SCENE_VARIABLE, scene_from_env_when};

use crate::args::Args;
use crate::console::Console;
use crate::seed;
use crate::ui::settings::SettingsWindow;
use crate::ui::shell::Shell;

const OF_CONSOLE: &str = "console";
const OF_SETTINGS: &str = "settings";

fn harness(args: Vec<OsString>, window: &mut Window, cx: &mut App) -> Entity<Shell> {
    let args = Args::parse(args).expect("the scene's arguments");
    seed::plant(&args.data);
    crate::root(args, window, cx)
}

#[test]
fn snapshot_scene() {
    let assets = Arc::new(());
    let scene = std::env::var(SCENE_VARIABLE).unwrap_or_default();
    let shot = if scene.starts_with(OF_CONSOLE) {
        scene_from_env_when(
            assets,
            crate::setup,
            |args, window, cx| {
                let shell = harness(args, window, cx);
                cx.new(|cx| Console::new(shell, window, cx))
            },
            Console::settled,
        )
    } else if scene.starts_with(OF_SETTINGS) {
        scene_from_env_when(
            assets,
            crate::setup,
            |args, window, cx| {
                let shell = harness(args, window, cx);
                cx.new(|cx| SettingsWindow::new(shell, window, cx))
            },
            SettingsWindow::settled,
        )
    } else {
        scene_from_env_when(assets, crate::setup, harness, |shell, cx| shell.settled(cx))
    };
    if let Some(shot) = shot {
        println!("snapshot {}", shot.image.display());
    }
}
