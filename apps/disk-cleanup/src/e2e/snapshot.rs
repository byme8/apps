use std::path::Path;
use std::sync::Arc;

use gpui::{AppContext, px, size};

use super::fake_ops::FakeOps;
use super::fixture::fixture;
use super::{COLUMNS_OPEN, WINDOW, isolate_from_shell};
use crate::app::{self, DiskView};
use crate::state::{Action, AppState, DevView};
use crate::theme;
use crate::tree::NodeId;

const SNAPSHOT: &str = "tests/snapshots/gpui-columns.png";
const CHANNEL_TOLERANCE: u8 = 8;
const MAX_DIFF_PIXELS: usize = 200;

// TEST_POINT: behaviour tests cannot see hand-painted rows, bars and icons; one image of the busiest state (selection path, cursor, a marked row, the inspector) catches visual regressions in them.
#[test]
#[cfg_attr(
    windows,
    ignore = "gpui_platform::current_headless_renderer() is Ok(None) on Windows at rev 498af67; only macOS (Metal) and Linux (wgpu) produce pixels"
)]
#[cfg_attr(
    target_os = "macos",
    ignore = "gpui_macos::MacPlatform requires the main thread, which Rust's default test harness does not run #[test] functions on"
)]
fn columns_look_like_the_baseline() {
    isolate_from_shell();
    let text_system = gpui_platform::current_platform(true).text_system();
    let mut cx = gpui::HeadlessAppContext::with_platform(
        text_system,
        Arc::new(()),
        gpui_platform::current_headless_renderer,
    );
    cx.update(|cx| {
        theme::install(cx);
        app::bind_keys(cx);
    });
    let window = cx
        .open_window(size(px(WINDOW.0), px(WINDOW.1)), |window, cx| {
            cx.new(|cx| {
                let mut state = AppState::with_tree(fixture(), Arc::<FakeOps>::default());
                state.dev_view = DevView::Off;
                DiskView::new(state, window, cx)
            })
        })
        .unwrap();
    cx.run_until_parked();
    cx.update(|cx| {
        window.update(cx, |view, _, cx| {
            let child = |view: &DiskView, parent: NodeId, name: &str| {
                let s = &view.state;
                let tree = s.tree.as_ref().unwrap();
                s.children(parent)
                    .iter()
                    .copied()
                    .find(|&id| tree.get(id).name == name)
                    .unwrap()
            };
            let root = view.state.tree.as_ref().unwrap().root;
            let cache = child(view, root, "cache.bin");
            let media = child(view, root, "media");
            let video = child(view, media, "video.mp4");
            view.dispatch(Action::Select { col: 0, id: cache }, cx);
            view.dispatch(Action::ToggleMark(cache), cx);
            view.dispatch(Action::Select { col: 0, id: media }, cx);
            view.dispatch(Action::Select { col: 1, id: video }, cx);
        })
    })
    .unwrap();
    cx.advance_clock(COLUMNS_OPEN);
    cx.run_until_parked();
    let (selection, marked) = cx.update(|cx| {
        window
            .read_with(cx, |view, _| {
                let s = &view.state;
                let tree = s.tree.as_ref().unwrap();
                let names = |ids: &mut dyn Iterator<Item = NodeId>| -> Vec<String> {
                    ids.map(|id| tree.get(id).name.clone()).collect()
                };
                (
                    names(&mut s.selection.iter().copied()),
                    names(&mut s.marked.iter().copied()),
                )
            })
            .unwrap()
    });
    assert_eq!(selection, ["media", "video.mp4"]);
    assert_eq!(marked, ["cache.bin"]);

    let image = cx.capture_screenshot(window.into()).unwrap();
    let (width, height) = (image.width(), image.height());
    assert_eq!((width, height), (WINDOW.0 as u32, WINDOW.1 as u32));
    let candidate = std::env::temp_dir().join("disk-cleanup-gpui-columns.new.png");
    let baseline = Path::new(env!("CARGO_MANIFEST_DIR")).join(SNAPSHOT);
    let Ok(bytes) = std::fs::read(&baseline) else {
        image.save(&candidate).unwrap();
        panic!(
            "no baseline at {}; review {} and copy it there",
            baseline.display(),
            candidate.display()
        );
    };
    let stored = cx
        .update(|cx| {
            gpui::Image::from_bytes(gpui::ImageFormat::Png, bytes).to_image_data(cx.svg_renderer())
        })
        .unwrap();
    let stored_size = stored.size(0);
    assert_eq!(
        (stored_size.width.0 as u32, stored_size.height.0 as u32),
        (width, height),
        "the baseline size differs"
    );
    let bgra = stored.as_bytes(0).unwrap();
    let differing = image
        .as_raw()
        .as_chunks::<4>()
        .0
        .iter()
        .zip(bgra.as_chunks::<4>().0)
        .filter(|(rgba, bgra)| {
            let expected = [bgra[2], bgra[1], bgra[0], bgra[3]];
            rgba.iter()
                .zip(expected)
                .any(|(&a, b)| a.abs_diff(b) > CHANNEL_TOLERANCE)
        })
        .count();
    if differing > MAX_DIFF_PIXELS {
        image.save(&candidate).unwrap();
        panic!(
            "{differing} pixels differ from {} by more than {CHANNEL_TOLERANCE} (limit {MAX_DIFF_PIXELS}); new image at {}",
            baseline.display(),
            candidate.display()
        );
    }
}
