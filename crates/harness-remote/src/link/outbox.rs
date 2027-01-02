use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use flume::{Receiver, Sender};

use crate::seal::MAX_MESSAGE;
use crate::wire::{self, Message};

const MAX_WAITING: usize = 1024;

#[derive(Clone)]
pub struct Outbox {
    messages: Sender<Vec<u8>>,
    bytes: Arc<AtomicUsize>,
}

pub struct Queue {
    messages: Receiver<Vec<u8>>,
    bytes: Arc<AtomicUsize>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Put {
    Waiting,
    TooLarge,
    Full,
}

pub fn outbox() -> (Outbox, Queue) {
    let (messages, waiting) = flume::bounded(MAX_WAITING);
    let bytes = Arc::new(AtomicUsize::new(0));
    let queue = Queue {
        messages: waiting,
        bytes: bytes.clone(),
    };
    (Outbox { messages, bytes }, queue)
}

impl Outbox {
    pub fn put(&self, message: &impl Message) -> Put {
        let Ok(message) = wire::write(message) else {
            return Put::TooLarge;
        };
        let length = message.len();
        if length > MAX_MESSAGE {
            return Put::TooLarge;
        }
        let waited = self.bytes.fetch_add(length, Ordering::Relaxed);
        if waited > MAX_MESSAGE || self.messages.try_send(message).is_err() {
            self.bytes.fetch_sub(length, Ordering::Relaxed);
            return Put::Full;
        }
        Put::Waiting
    }

    pub fn waiting(&self) -> usize {
        self.bytes.load(Ordering::Relaxed)
    }
}

impl Queue {
    pub async fn next(&self) -> Option<Vec<u8>> {
        self.messages.recv_async().await.ok()
    }

    pub fn sent(&self, length: usize) {
        self.bytes.fetch_sub(length, Ordering::Relaxed);
    }
}
