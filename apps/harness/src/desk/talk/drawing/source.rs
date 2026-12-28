use std::sync::Arc;

use crate::harness::names::Names;
use crate::thread::Thread;
use crate::thread::permission::Asked;
use crate::thread::question::Asking;
use crate::thread::requests::{Open, Requested};
use crate::thread::sub_agents::run::Run;
use crate::thread::transcript::Transcript;

#[derive(Clone, Copy)]
pub struct Source<'a> {
    thread: &'a Thread,
    run: Option<&'a Run>,
}

impl<'a> Source<'a> {
    pub fn of_thread(thread: &'a Thread) -> Self {
        Self { thread, run: None }
    }

    pub fn of_run(thread: &'a Thread, run: &'a Run) -> Self {
        Self {
            thread,
            run: Some(run),
        }
    }

    pub fn transcript(&self) -> &'a Transcript {
        self.run
            .map_or_else(|| self.thread.transcript(), Run::transcript)
    }

    pub fn in_turn(&self) -> bool {
        self.run
            .map_or_else(|| self.thread.in_turn(), |run| run.about.is_working())
    }

    pub fn names(&self) -> &'a Arc<Names> {
        self.thread.names()
    }

    pub fn permissions(&self) -> &'a Open<Asked> {
        self.thread.permissions()
    }

    pub fn questions(&self) -> &'a Open<Asking> {
        self.thread.questions()
    }

    pub fn requested(&self, tool: &str) -> Requested<'a> {
        self.thread.requested(tool)
    }
}
