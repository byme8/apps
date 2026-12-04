use std::fs;
use std::path::PathBuf;

use gpui::{TestAppContext, px};

use super::fake_ops::Threads;
use super::harness::launch;

const STATUS_BAR_HEIGHT: f32 = 23.0;
const SCAN_FILES: usize = 20;
const MAX_POLLS: usize = 100;

struct ScanTarget(PathBuf);

impl ScanTarget {
    fn create() -> Self {
        let dir =
            std::env::temp_dir().join(format!("disk-cleanup-e2e-cancel-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        for i in 0..SCAN_FILES {
            fs::write(dir.join(format!("file-{i:02}.bin")), [0u8; 16]).unwrap();
        }
        Self(dir)
    }
}

impl Drop for ScanTarget {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

// TEST_POINT: the kit restyle changed the status bar's padding and hairline, and its height feeds the layout of every screen, so it is pinned at 23.
#[gpui::test]
fn status_bar_is_23_high(cx: &mut TestAppContext) {
    let mut app = launch(cx, Default::default(), Threads::default().spawner());
    let bars = app.inspected("status bar");
    assert_eq!(bars.len(), 1);
    assert_eq!(bars[0].size.height, px(STATUS_BAR_HEIGHT));
}

// TEST_POINT: the Cancel link is the only way to stop a folder rescan while the tree stays visible; clicking it must raise the cancel flag and the finished scan must report a partial result. The target is a temp dir the test creates, and the poll tick is withheld until after the click so the link is on screen deterministically.
#[gpui::test]
fn status_bar_cancel_link_cancels_a_rescan(cx: &mut TestAppContext) {
    let target = ScanTarget::create();
    let mut app = launch(cx, Default::default(), Threads::default().spawner());
    assert!(app.bounds("status-cancel-scan").is_none());

    let path = target.0.clone();
    app.view.update(app.cx, |view, _| {
        let root = view.state.tree.as_ref().unwrap().root;
        view.state.start_scan(path, Some(root));
    });
    app.frame();
    assert!(app.state(|s| s.scan.is_some()));

    app.click_button("status-cancel-scan");
    assert!(app.state(|s| s.scan.as_ref().unwrap().progress.cancelled()));

    let mut polls = 0;
    while app.state(|s| s.scan.is_some()) {
        assert!(polls < MAX_POLLS, "the cancelled scan never finished");
        app.poll();
        polls += 1;
    }
    let status = app.status();
    assert!(status.ends_with("(cancelled, partial)"), "{status}");
    assert!(app.bounds("status-cancel-scan").is_none());
}
