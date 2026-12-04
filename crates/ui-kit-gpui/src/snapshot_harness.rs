use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use gpui::{
    App, AssetSource, Entity, HeadlessAppContext, Render, Window, WindowHandle, px, size,
};

use crate::{inspect, snapshot};

pub const WIDTH: f32 = 1300.0;
pub const HEIGHT: f32 = 800.0;
pub const OUT_VARIABLE: &str = "UI_KIT_SNAPSHOT_OUT";
const SETTLE: Duration = Duration::from_secs(2);
const TICK: Duration = Duration::from_millis(100);
const REAL_WAIT: Duration = Duration::from_millis(50);
const STABLE_FRAMES: usize = 10;
const MAX_FRAMES: usize = 200;

#[cfg(target_os = "macos")]
fn text_system() -> Arc<dyn gpui::PlatformTextSystem> {
    Arc::new(gpui_apple::AppleTextSystem::new())
}

#[cfg(not(target_os = "macos"))]
fn text_system() -> Arc<dyn gpui::PlatformTextSystem> {
    gpui_platform::bench_text_system()
}

pub fn out_dir() -> PathBuf {
    std::env::var_os(OUT_VARIABLE)
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("nobs-snapshots"))
}

pub const SCENE_VARIABLE: &str = "UI_KIT_SNAPSHOT_SCENE";
pub const ARGS_VARIABLE: &str = "UI_KIT_SNAPSHOT_ARGS";
pub const CWD_VARIABLE: &str = "UI_KIT_SNAPSHOT_CWD";
const ARG_SEPARATOR: char = '\u{1f}';

pub fn scene_from_env<V: Render + 'static>(
    assets: Arc<dyn AssetSource>,
    setup: impl FnOnce(&mut App),
    root: impl FnOnce(Vec<std::ffi::OsString>, &mut Window, &mut App) -> Entity<V>,
) -> Option<Shot> {
    let name = std::env::var(SCENE_VARIABLE).ok()?;
    let args: Vec<std::ffi::OsString> = std::env::var(ARGS_VARIABLE)
        .unwrap_or_default()
        .split(ARG_SEPARATOR)
        .filter(|a| !a.is_empty())
        .map(Into::into)
        .collect();
    if let Some(dir) = std::env::var_os(CWD_VARIABLE) {
        std::env::set_current_dir(dir).expect("enter the scene folder");
    }
    Some(capture(&name, assets, setup, move |window, cx| {
        root(args, window, cx)
    }))
}

pub struct Shot {
    pub image: PathBuf,
    pub txt: PathBuf,
}

pub fn capture<V: Render + 'static>(
    name: &str,
    assets: Arc<dyn AssetSource>,
    setup: impl FnOnce(&mut App),
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
) -> Shot {
    capture_sized(name, (WIDTH, HEIGHT), assets, setup, build)
}

pub fn capture_sized<V: Render + 'static>(
    name: &str,
    (width, height): (f32, f32),
    assets: Arc<dyn AssetSource>,
    setup: impl FnOnce(&mut App),
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
) -> Shot {
    snapshot::enable_for_harness();
    let mut cx = HeadlessAppContext::with_platform(
        text_system(),
        assets,
        gpui_platform::current_headless_renderer,
    );
    cx.update(setup);
    let handle: WindowHandle<V> = cx
        .open_window(size(px(width), px(height)), build)
        .expect("open a headless window");
    let window = handle.into();
    cx.allow_parking();
    let mut layout = String::new();
    let mut stable = 0;
    for _ in 0..MAX_FRAMES {
        cx.run_until_parked();
        cx.advance_clock(TICK);
        std::thread::sleep(REAL_WAIT);
        let next = cx
            .update_window(window, |_, window, cx| {
                window.refresh();
                window.draw(cx).clear(cx);
                snapshot::layout_text(window.viewport_size(), inspect::entries(cx))
            })
            .expect("draw the headless window");
        stable = if next == layout { stable + 1 } else { 0 };
        layout = next;
        if stable >= STABLE_FRAMES {
            break;
        }
    }
    cx.advance_clock(SETTLE);
    cx.run_until_parked();
    cx.update_window(window, |_, window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    })
    .expect("draw the final frame");
    let image = cx
        .capture_screenshot(window)
        .expect("render the headless window");
    let dir = out_dir();
    std::fs::create_dir_all(&dir).expect("create the snapshot output folder");
    let shot = Shot {
        image: dir.join(format!("{name}.webp")),
        txt: dir.join(format!("{name}.txt")),
    };
    let file = std::fs::File::create(&shot.image).expect("create the snapshot image");
    image::codecs::webp::WebPEncoder::new_lossless(std::io::BufWriter::new(file))
        .encode(
            image.as_raw(),
            image.width(),
            image.height(),
            image::ExtendedColorType::Rgba8,
        )
        .expect("write the snapshot image");
    std::fs::write(&shot.txt, layout).expect("write the snapshot layout");
    shot
}
