mod closing;
mod linked;
mod renders;
mod saving;

use std::time::{Duration, Instant};

use gpui::{Bounds, Entity, Modifiers, Pixels, TestAppContext, VisualTestContext, px, size};
use ui_kit_gpui::inspect;

use crate::app::{Action, App, Source};
use crate::audio::Pcm;
use crate::flow::{Filter, Flow, Kind, Link};
use crate::project::{Project, Track};
use crate::test_folder::Folder;

const WINDOW: (f32, f32) = (1300.0, 800.0);
const RATE: u32 = 8_000;
const LIMIT: Duration = Duration::from_secs(10);
const TICK: Duration = Duration::from_millis(50);
const PAUSE: Duration = Duration::from_millis(5);

fn take() -> Pcm {
    Pcm {
        samples: (0..RATE)
            .map(|i| (i % 100) as f32 * 100.0 / 32_768.0)
            .collect(),
        ..Pcm::new(RATE, 1)
    }
}

fn track(name: &str, source: &str) -> Track {
    let (group, frames) = ("Recordings".into(), RATE as u64);
    Track::new(name.into(), group, source.into(), RATE, frames)
}

fn project(name: &str, count: u64, set_up: impl FnOnce(&Folder, &mut Project)) -> Folder {
    let folder = Folder::new(name);
    folder.wav("take.wav", &take());
    let mut project = Project::new();
    project.dir = Some(folder.path().to_path_buf());
    for id in 1..=count {
        project.add_track(track(&format!("Take {id}"), "take.wav"), None);
    }
    set_up(&folder, &mut project);
    project.save().unwrap();
    folder
}

fn gain_filters(gain_db: f64) -> Vec<Filter> {
    vec![Kind::Gain { gain_db }.into()]
}

fn gain(db: f64) -> Flow {
    Flow {
        link: Link::Voice {
            filters: gain_filters(db),
        },
        changes: None,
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

    fn read<T>(&mut self, read: impl FnOnce(&App) -> T) -> T {
        self.app.update(self.cx, |app, _| read(app))
    }

    fn act<T>(&mut self, act: impl FnOnce(&mut App) -> T) -> T {
        let result = self.app.update(self.cx, |app, cx| {
            cx.notify();
            act(app)
        });
        self.cx.run_until_parked();
        result
    }

    fn apply(&mut self, action: Action) {
        let app = self.app.clone();
        self.cx.update(|window, cx| {
            app.update(cx, |app, cx| {
                app.apply(action, window, cx);
                cx.notify();
            });
        });
        self.cx.run_until_parked();
    }

    fn click(&mut self, name: &str) {
        let found = self.named(name);
        assert_eq!(found.len(), 1, "{name}");
        self.cx.simulate_click(found[0].center(), Modifiers::none());
        self.cx.run_until_parked();
        self.frame();
    }

    fn press(&mut self, keys: &str) {
        self.cx.simulate_keystrokes(keys);
        self.frame();
    }

    fn tick(&mut self) {
        self.cx.executor().advance_clock(TICK);
        self.cx.run_until_parked();
    }

    fn wait(&mut self, what: &str, done: impl Fn(&App) -> bool) {
        let started = Instant::now();
        loop {
            self.tick();
            if self.read(&done) {
                break;
            }
            assert!(started.elapsed() < LIMIT, "no {what}");
            std::thread::sleep(PAUSE);
        }
    }

    fn wait_closed(&mut self) {
        let started = Instant::now();
        while !self.cx.windows().is_empty() {
            self.tick();
            assert!(started.elapsed() < LIMIT, "not closed");
            std::thread::sleep(PAUSE);
        }
    }

    fn settle(&mut self) {
        self.wait("settled tracks", |app| {
            app.project.tracks.iter().all(|track| {
                matches!(app.source(track), Some(Source::Ready(_)))
                    && app.shown(track).processing.is_none()
            })
        });
    }
}

// TEST_POINT: the group row ("Recordings") must be exactly the kit's row height, 22 px, so the lanes start right under it and the waveform view stays aligned with the shared row metric.
#[gpui::test]
fn group_row_is_one_kit_row_high(cx: &mut TestAppContext) {
    let folder = project("group-height", 2, |_, _| {});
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
    let folder = project("lane-click", 2, |_, _| {});
    let mut session = launch(cx, &folder);
    assert_eq!(session.selected(), Some(1));
    let waves = session.named("waveform");
    assert_eq!(waves.len(), 2);
    let at = waves[1].center();
    session.cx.simulate_click(at, Modifiers::none());
    session.cx.run_until_parked();
    assert_eq!(session.selected(), Some(2));
}
