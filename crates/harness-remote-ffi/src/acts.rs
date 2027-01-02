use std::sync::{Mutex, MutexGuard, PoisonError};

use harness_remote::link::Client;
use harness_remote::wire::{Act, ActResult, FromClient, Id, MOST_TEXT};

use crate::remote::RemoteLink;

const NOT_KNOWN: &str = "Your Mac answered in a way that this app does not know yet. \
     Look in the thread before you send it again.";

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum SendEnd {
    Sent,
    Steered,
    Queued { is_held: bool },
    Refused { why: String },
}

impl From<ActResult> for SendEnd {
    fn from(result: ActResult) -> Self {
        match result {
            ActResult::Sent {} => Self::Sent,
            ActResult::Steered {} => Self::Steered,
            ActResult::Queued { is_held } => Self::Queued { is_held },
            ActResult::Refused { why } => Self::Refused { why },
            ActResult::Unknown => Self::Refused {
                why: NOT_KNOWN.to_owned(),
            },
        }
    }
}

#[derive(Default)]
pub struct PresentRun(Mutex<Option<Id>>);

impl PresentRun {
    fn lock(&self) -> MutexGuard<'_, Option<Id>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn turn_to(&self, run: Option<Id>) {
        *self.lock() = run;
    }

    fn send_in(&self, run: &str, client: &Client, message: &FromClient) -> bool {
        let present = self.lock();
        present.as_ref().is_some_and(|id| id.as_str() == run) && client.send(message)
    }
}

#[uniffi::export]
pub fn new_id() -> String {
    Id::random().as_str().to_owned()
}

#[uniffi::export]
pub fn most_text() -> u64 {
    MOST_TEXT as u64
}

#[uniffi::export]
impl RemoteLink {
    pub fn send(&self, thread: u64, id: String, run: String, text: String) -> bool {
        let Ok(id) = Id::try_from(id) else {
            return false;
        };
        let act = Act::Send { thread, text };
        self.run
            .send_in(&run, &self.client, &FromClient::Act { id, act })
    }
}
