use std::path::{Path, PathBuf};

use gpui::{Bounds, Entity, Modifiers, Pixels, TestAppContext, VisualTestContext, px, size};
use ui_kit_gpui::inspect;

use crate::app::App;

const WINDOW: (f32, f32) = (1300.0, 800.0);
const RATE: u32 = 8_000;

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("nobs-audio-e2e-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: RATE,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(dir.join("take.wav"), spec).unwrap();
        for i in 0..RATE {
            writer.write_sample((i % 100) as i16 * 100).unwrap();
        }
        writer.finalize().unwrap();
        let track = |id: u64| {
            serde_json::json!({
                "id": id, "name": format!("Take {id}"), "group": "Recordings",
                "source": "take.wav", "rate": RATE, "frames": RATE, "offset": 0.0, "mods": [],
            })
        };
        let project = serde_json::json!({
            "version": 2, "name": "E2E", "groups": ["Recordings"],
            "tracks": [track(1), track(2)], "next_id": 3,
        });
        std::fs::write(dir.join("project.json"), project.to_string()).unwrap();
        Self(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Session {
    cx: &'static mut VisualTestContext,
    app: Entity<App>,
}

fn launch(cx: &mut TestAppContext, folder: &Folder) -> Session {
    ui_kit_gpui::snapshot::enable_for_harness();
    cx.update(crate::setup);
    let dir = folder.path().to_path_buf();
    let window = cx.open_window(size(px(WINDOW.0), px(WINDOW.1)), move |window, cx| {
        App::new(Some(dir), window, cx)
    });
    let app = window.root(cx).unwrap();
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    cx.run_until_parked();
    let mut session = Session { cx, app };
    session.frame();
    session
}

impl Session {
    fn frame(&mut self) {
        self.app.update(self.cx, |_, cx| cx.notify());
        self.cx.run_until_parked();
    }

    fn named(&mut self, name: &str) -> Vec<Bounds<Pixels>> {
        self.frame();
        self.cx.update(|_, cx| {
            inspect::entries(cx)
                .iter()
                .filter(|e| e.name.as_ref() == name)
                .map(|e| e.bounds)
                .collect()
        })
    }

    fn selected(&mut self) -> Option<u64> {
        self.app.update(self.cx, |app, _| app.selected)
    }
}

// TEST_POINT: the group row ("Recordings") must be exactly the kit's row height, 22 px, so the lanes start right under it and the waveform view stays aligned with the shared row metric.
#[gpui::test]
fn group_row_is_one_kit_row_high(cx: &mut TestAppContext) {
    let folder = Folder::new("group-height");
    let mut session = launch(cx, &folder);
    let lanes = session.named("lanes");
    let lane = session.named("lane");
    assert_eq!(lanes.len(), 1);
    assert_eq!(lane.len(), 2);
    assert_eq!(lane[0].top() - lanes[0].top(), px(22.0));
    assert_eq!(lane[1].top() - lane[0].top(), px(98.0));
}

// TEST_POINT: after the group row shrank to 22 px, a click must still land on the lane drawn under the pointer; clicking the second lane must select it, not the first.
#[gpui::test]
fn click_below_group_row_selects_that_lane(cx: &mut TestAppContext) {
    let folder = Folder::new("lane-click");
    let mut session = launch(cx, &folder);
    assert_eq!(session.selected(), Some(1));
    let waves = session.named("waveform");
    assert_eq!(waves.len(), 2);
    let at = waves[1].center();
    session.cx.simulate_click(at, Modifiers::none());
    session.cx.run_until_parked();
    assert_eq!(session.selected(), Some(2));
}
