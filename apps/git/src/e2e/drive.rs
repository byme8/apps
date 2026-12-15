use std::path::Path;

use super::App;
use super::fixture::Repo;

pub struct StateDir(Repo);

impl StateDir {
    pub fn new(test: &str) -> StateDir {
        StateDir(Repo::empty(&format!("{test}-state")))
    }

    pub fn path(&self) -> &Path {
        self.0.path()
    }
}

impl App {
    pub fn wait_idle(&mut self) {
        self.wait("the operation and the reload to finish", |s| {
            !s.busy() && !s.meta_loading && !s.log.loading
        });
    }

    pub fn menu_pick(&mut self, position: usize) {
        for _ in 0..position {
            self.press("down");
        }
        self.press("enter");
    }

    pub fn note(&mut self) -> Option<(String, bool)> {
        self.read(|s, _| s.ops.note.clone())
    }

    pub fn confirm(&mut self) {
        self.act(|s, _, cx| s.confirm_dialog(cx));
        self.wait_idle();
    }

    pub fn menu_open(&mut self) -> bool {
        self.read(|s, _| s.menu.is_some())
    }

    pub fn with_state(&mut self, dir: &StateDir) {
        let path = dir.path().to_path_buf();
        self.act(|s, _, cx| s.set_state_dir(Some(path), cx));
        self.settle();
    }
}
