pub mod input;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{
    AnyWindowHandle, App, AssetSource, Entity, HeadlessAppContext, Render, Window, WindowHandle,
    px, size,
};

use crate::snapshot;

pub const WIDTH: f32 = 1300.0;
pub const HEIGHT: f32 = 800.0;
pub const OUT_VARIABLE: &str = "UI_KIT_SNAPSHOT_OUT";
const SETTLE: Duration = Duration::from_secs(2);
const TICK: Duration = Duration::from_millis(100);
const REAL_WAIT: Duration = Duration::from_millis(50);
const READY_WAIT: Duration = Duration::from_secs(20);
const STABLE_FRAMES: usize = 10;
const MAX_FRAMES: usize = 200;

#[cfg(target_os = "macos")]
pub fn text_system() -> Arc<dyn gpui::PlatformTextSystem> {
    Arc::new(gpui_apple::AppleTextSystem::new())
}

#[cfg(not(target_os = "macos"))]
pub fn text_system() -> Arc<dyn gpui::PlatformTextSystem> {
    gpui_platform::bench_text_system()
}

pub fn out_dir() -> PathBuf {
    std::env::var_os(OUT_VARIABLE)
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("a-snapshots"))
}

pub const SCENE_VARIABLE: &str = "UI_KIT_SNAPSHOT_SCENE";
pub const ARGS_VARIABLE: &str = "UI_KIT_SNAPSHOT_ARGS";
pub const CWD_VARIABLE: &str = "UI_KIT_SNAPSHOT_CWD";
pub const STEPS_VARIABLE: &str = "UI_KIT_SNAPSHOT_STEPS";
pub const SIZE_VARIABLE: &str = "UI_KIT_SNAPSHOT_SIZE";
pub const READY_VARIABLE: &str = "UI_KIT_SNAPSHOT_READY_SECONDS";
const ARG_SEPARATOR: char = '\u{1f}';

fn ready_wait() -> Duration {
    let chosen = std::env::var(READY_VARIABLE).ok();
    let seconds = chosen.and_then(|seconds| seconds.trim().parse().ok());
    seconds.map_or(READY_WAIT, Duration::from_secs)
}

fn listed(variable: &str) -> Vec<String> {
    std::env::var(variable)
        .unwrap_or_default()
        .split(ARG_SEPARATOR)
        .filter(|item| !item.is_empty())
        .map(str::to_string)
        .collect()
}

fn size_from_env() -> Option<(f32, f32)> {
    let size = std::env::var(SIZE_VARIABLE).ok()?;
    let (width, height) = size.split_once('x')?;
    Some((width.parse().ok()?, height.parse().ok()?))
}

pub fn scene_from_env<V: Render + 'static>(
    assets: Arc<dyn AssetSource>,
    setup: impl FnOnce(&mut App),
    root: impl FnOnce(Vec<std::ffi::OsString>, &mut Window, &mut App) -> Entity<V>,
) -> Option<Shot> {
    scene_from_env_when(assets, setup, root, |_, _| true)
}

pub fn scene_from_env_when<V: Render + 'static>(
    assets: Arc<dyn AssetSource>,
    setup: impl FnOnce(&mut App),
    root: impl FnOnce(Vec<std::ffi::OsString>, &mut Window, &mut App) -> Entity<V>,
    ready: impl Fn(&V, &App) -> bool,
) -> Option<Shot> {
    let name = std::env::var(SCENE_VARIABLE).ok()?;
    let args = listed(ARGS_VARIABLE).into_iter().map(Into::into).collect();
    if let Some(dir) = std::env::var_os(CWD_VARIABLE) {
        std::env::set_current_dir(dir).expect("enter the scene folder");
    }
    let scene = Scene {
        name: &name,
        size: size_from_env().unwrap_or((WIDTH, HEIGHT)),
        steps: &listed(STEPS_VARIABLE),
    };
    Some(capture_when(
        scene,
        assets,
        setup,
        move |window, cx| root(args, window, cx),
        ready,
    ))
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
    size: (f32, f32),
    assets: Arc<dyn AssetSource>,
    setup: impl FnOnce(&mut App),
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
) -> Shot {
    let scene = Scene {
        name,
        size,
        steps: &[],
    };
    capture_when(scene, assets, setup, build, |_, _| true)
}

pub struct Scene<'a> {
    pub name: &'a str,
    pub size: (f32, f32),
    pub steps: &'a [String],
}

fn tick(cx: &mut HeadlessAppContext, window: AnyWindowHandle) -> String {
    cx.run_until_parked();
    cx.advance_clock(TICK);
    std::thread::sleep(REAL_WAIT);
    input::draw(cx, window)
}

fn settle(cx: &mut HeadlessAppContext, window: AnyWindowHandle) -> String {
    let mut layout = input::draw(cx, window);
    let mut stable = 0;
    for _ in 0..MAX_FRAMES {
        let next = tick(cx, window);
        stable = if next == layout { stable + 1 } else { 0 };
        layout = next;
        if stable >= STABLE_FRAMES {
            break;
        }
    }
    layout
}

pub fn capture_when<V: Render + 'static>(
    Scene {
        name,
        size: (width, height),
        steps,
    }: Scene,
    assets: Arc<dyn AssetSource>,
    setup: impl FnOnce(&mut App),
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
    ready: impl Fn(&V, &App) -> bool,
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
    let ready_wait = ready_wait();
    let deadline = Instant::now() + ready_wait;
    loop {
        tick(&mut cx, window);
        if cx.update(|cx| handle.read(cx).is_ok_and(|view| ready(view, cx))) {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the scene {name} is not ready after {ready_wait:?}"
        );
    }
    let mut layout = settle(&mut cx, window);
    for step in steps {
        input::perform(&mut cx, window, step);
        layout = settle(&mut cx, window);
    }
    cx.advance_clock(SETTLE);
    cx.run_until_parked();
    input::draw(&mut cx, window);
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
