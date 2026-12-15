use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use gpui::TestAppContext;

use super::CALL_TIMEOUT;
use crate::ops::FileOps;
use crate::state::Spawner;

#[derive(Default)]
pub(super) struct FakeOps {
    deleted: Mutex<Vec<(PathBuf, bool)>>,
    pub(super) opened: Mutex<Vec<PathBuf>>,
    pub(super) revealed: Mutex<Vec<PathBuf>>,
    delete_gate: Mutex<Option<Receiver<()>>>,
    calls: Mutex<Option<Sender<()>>>,
    failing: Vec<PathBuf>,
}

pub(super) struct Gate {
    permit: Sender<()>,
    calls: Receiver<()>,
}

impl Gate {
    pub(super) fn open_one(&self) {
        self.permit.send(()).unwrap();
    }

    pub(super) fn wait_for_call(&self) {
        self.calls
            .recv_timeout(CALL_TIMEOUT)
            .expect("the delete job never called the ops");
    }
}

impl FakeOps {
    pub(super) fn failing(paths: &[PathBuf]) -> Arc<Self> {
        Arc::new(Self {
            failing: paths.to_vec(),
            ..Self::default()
        })
    }

    pub(super) fn gated() -> (Arc<Self>, Gate) {
        Self::gated_failing(&[])
    }

    pub(super) fn gated_failing(paths: &[PathBuf]) -> (Arc<Self>, Gate) {
        let (permit, gate) = mpsc::channel();
        let (called, calls) = mpsc::channel();
        let ops = Self {
            delete_gate: Mutex::new(Some(gate)),
            calls: Mutex::new(Some(called)),
            failing: paths.to_vec(),
            ..Self::default()
        };
        (Arc::new(ops), Gate { permit, calls })
    }

    pub(super) fn deleted(&self) -> Vec<(PathBuf, bool)> {
        self.deleted.lock().unwrap().clone()
    }
}

impl FileOps for FakeOps {
    fn delete(&self, path: &Path, permanent: bool) -> Result<(), String> {
        self.deleted
            .lock()
            .unwrap()
            .push((path.to_owned(), permanent));
        if let Some(calls) = &*self.calls.lock().unwrap() {
            let _ = calls.send(());
        }
        if let Some(gate) = &*self.delete_gate.lock().unwrap() {
            let _ = gate.recv();
        }
        if self.failing.iter().any(|p| p == path) {
            return Err("access denied".into());
        }
        Ok(())
    }

    fn open(&self, path: &Path) {
        self.opened.lock().unwrap().push(path.to_owned());
    }

    fn reveal(&self, path: &Path) {
        self.revealed.lock().unwrap().push(path.to_owned());
    }
}

#[derive(Clone, Default)]
pub(super) struct Threads(Rc<RefCell<Vec<JoinHandle<()>>>>);

impl Threads {
    pub(super) fn spawner(&self) -> Spawner {
        let threads = self.clone();
        Rc::new(move |job| threads.0.borrow_mut().push(std::thread::spawn(job)))
    }

    pub(super) fn join(&self) {
        for thread in self.0.borrow_mut().drain(..) {
            thread.join().unwrap();
        }
    }
}

pub(super) fn executor_spawner(cx: &TestAppContext) -> Spawner {
    let executor = cx.executor();
    Rc::new(move |job| executor.spawn(async move { job() }).detach())
}
