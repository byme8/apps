use std::path::PathBuf;
use std::sync::Mutex;

use super::{Harness, HarnessThread, Taken, ThreadState};

pub struct Fake;

pub const NAME: &str = "Fake harness";

pub struct Sent {
    pub thread: String,
    pub message: String,
}

static SENT: Mutex<Vec<Sent>> = Mutex::new(Vec::new());

pub fn take_sent() -> Vec<Sent> {
    std::mem::take(&mut *SENT.lock().unwrap())
}

pub fn thread(project: &str, id: &str, updated: i64, state: ThreadState) -> HarnessThread {
    HarnessThread {
        harness: NAME,
        id: id.into(),
        title: format!("Thread {id}"),
        state,
        project: project.into(),
        updated: Some(updated),
    }
}

impl Harness for Fake {
    fn name(&self) -> &'static str {
        NAME
    }

    fn available(&self) -> bool {
        true
    }

    fn threads(&self, _: &[PathBuf]) -> Result<Vec<HarnessThread>, String> {
        Ok(vec![
            thread("Core", "core-old", 100, ThreadState::Idle),
            thread("Git", "git-busy", 300, ThreadState::Running),
            thread("Core", "core-new", 200, ThreadState::Waiting),
        ])
    }

    fn send(&self, thread: &str, message: &str) -> Result<Taken, String> {
        SENT.lock().unwrap().push(Sent {
            thread: thread.into(),
            message: message.into(),
        });
        Ok(Taken::Sent)
    }
}
