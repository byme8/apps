mod ask_agent;
mod branches;
mod branchflow;
mod changes;
mod changes_commit;
mod changes_message;
mod cleanup;
mod compare;
mod dialogs;
mod drive;
pub(crate) mod fixture;
mod folder;
mod history;
mod keyboard;
mod log;
mod menus;
mod plain_folder;
mod popups;
mod pull;
mod races;
mod recent;
mod second_start;
mod sidebar;
mod tabs;
mod title;
mod tree;
mod worktrees;

use std::time::{Duration, Instant};

use gpui::{App as GpuiApp, Entity, TestAppContext, VisualTestContext, px, size};

use crate::theme;
use crate::ui::shell::{Shell, View};
use fixture::Repo;

#[cfg(not(debug_assertions))]
compile_error!("e2e tests need a debug build: gpui's debug_selector is a no-op in release");

const WINDOW: (f32, f32) = (1280.0, 900.0);
const LOG_POLL: Duration = Duration::from_millis(50);
const LIMIT: Duration = Duration::from_secs(20);

pub struct App {
    cx: &'static mut VisualTestContext,
    pub view: Entity<Shell>,
}

pub fn launch(cx: &mut TestAppContext, repo: &Repo) -> App {
    cx.executor().allow_parking();
    cx.update(|cx| {
        theme::install(cx);
        crate::ui::keys::bind_all(cx, &crate::keymap_file::KeymapFile::default());
    });
    let path = repo.path().to_path_buf();
    let window = cx.open_window(size(px(WINDOW.0), px(WINDOW.1)), move |window, cx| {
        Shell::new(Some(path), window, cx)
    });
    let view = window.root(cx).unwrap();
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    let mut app = App { cx, view };
    app.wait("the repository to load", |s| {
        s.repo.is_some() && !s.meta_loading && !s.log.loading && s.head.hash.is_some()
    });
    app
}

impl App {
    pub fn read<R>(&mut self, f: impl FnOnce(&Shell, &GpuiApp) -> R) -> R {
        self.view.update(self.cx, |shell, cx| f(shell, cx))
    }

    pub fn act<R>(
        &mut self,
        f: impl FnOnce(&mut Shell, &mut gpui::Window, &mut gpui::Context<Shell>) -> R,
    ) -> R {
        let r = self.view.update_in(self.cx, f);
        self.cx.run_until_parked();
        r
    }

    pub fn settle(&mut self) {
        self.cx.executor().advance_clock(LOG_POLL);
        self.cx.run_until_parked();
    }

    pub fn wait(&mut self, what: &str, done: impl Fn(&Shell) -> bool) {
        let start = Instant::now();
        loop {
            self.settle();
            if self.read(|s, _| done(s)) {
                return;
            }
            assert!(start.elapsed() < LIMIT, "timed out waiting for {what}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    pub fn wait_compare(
        &mut self,
        what: &str,
        done: impl Fn(&crate::ui::compare::CompareView, &GpuiApp) -> bool,
    ) {
        let start = Instant::now();
        loop {
            self.settle();
            let compare = self
                .read(|s, _| s.compare.clone())
                .expect("the compare view exists");
            if self.read(|_, cx| done(compare.read(cx), cx)) {
                return;
            }
            assert!(start.elapsed() < LIMIT, "timed out waiting for {what}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    pub fn compare<R>(
        &mut self,
        f: impl FnOnce(
            &mut crate::ui::compare::CompareView,
            &mut gpui::Context<crate::ui::compare::CompareView>,
        ) -> R,
    ) -> R {
        let compare = self
            .read(|s, _| s.compare.clone())
            .expect("the compare view exists");
        let r = compare.update(self.cx, f);
        self.cx.run_until_parked();
        r
    }

    pub fn open_compare(&mut self, a: &str, b: &str) {
        let (a, b) = (a.to_string(), b.to_string());
        self.act(|s, window, cx| s.open_compare(a, b, window, cx));
        self.wait_compare("the comparison to load", |c, _| c.probe_loaded());
    }

    pub fn press(&mut self, keys: &str) {
        self.cx.simulate_keystrokes(keys);
        self.cx.run_until_parked();
    }

    pub fn type_text(&mut self, text: &str) {
        self.cx.simulate_input(text);
        self.cx.run_until_parked();
    }

    pub fn view_is(&mut self, view: View) -> bool {
        self.read(|s, _| s.view == view)
    }
}
