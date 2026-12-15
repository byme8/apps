use std::sync::{Arc, Mutex};

use flume::{Receiver, Sender};

use super::{Command, SampleResult, Sampler, Snapshot};

#[derive(Clone)]
pub struct Script(Arc<Mutex<State>>);

struct State {
    results: Sender<SampleResult>,
    running: bool,
    held: Option<Snapshot>,
}

impl State {
    fn deliver(&mut self) {
        if let Some(snapshot) = self.held.take() {
            let _ = self.results.send(Ok(snapshot));
        }
    }
}

impl Script {
    pub fn start(running: bool) -> (Sampler, Receiver<SampleResult>, Script) {
        let (results, outbox) = flume::unbounded();
        let script = Script(Arc::new(Mutex::new(State {
            results,
            running,
            held: None,
        })));
        (Sampler::Script(script.clone()), outbox, script)
    }

    pub fn push(&self, snapshot: Snapshot) {
        let mut state = self.0.lock().unwrap();
        state.held = Some(snapshot);
        if state.running {
            state.deliver();
        }
    }

    pub(super) fn command(&self, command: Command) {
        let mut state = self.0.lock().unwrap();
        match command {
            Command::Interval(interval) => {
                state.running = interval.is_some();
            }
            Command::Now => state.deliver(),
            Command::OpenMachine => {}
        }
    }
}
