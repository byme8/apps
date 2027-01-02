use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError, Weak};

use harness_remote::link::Client;
use harness_remote::wire::{FromClient, FromHost};

use super::TalkNews;
use super::held::{Heard, Held};

#[derive(uniffi::Object)]
pub struct OpenThread {
    thread: u64,
    held: Mutex<Held>,
}

#[uniffi::export]
impl OpenThread {
    #[uniffi::constructor]
    pub fn new(thread: u64) -> Self {
        Self {
            thread,
            held: Mutex::default(),
        }
    }
}

impl OpenThread {
    fn held(&self) -> MutexGuard<'_, Held> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub enum Told {
    News(TalkNews),
    NotOpen { thread: u64, why: String },
}

#[derive(Default)]
pub struct Reading {
    client: OnceLock<Weak<Client>>,
    open: Mutex<Option<Arc<OpenThread>>>,
}

impl Reading {
    pub fn speaks_through(&self, client: &Arc<Client>) {
        let _ = self.client.set(Arc::downgrade(client));
    }

    fn send(&self, message: &FromClient) -> bool {
        let client = self.client.get().and_then(Weak::upgrade);
        client.is_some_and(|client| client.send(message))
    }

    fn present(&self) -> Option<Arc<OpenThread>> {
        let open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
        open.clone()
    }

    fn turn_to(&self, next: Option<Arc<OpenThread>>) {
        *self.open.lock().unwrap_or_else(PoisonError::into_inner) = next;
    }

    pub fn open(&self, thread: Arc<OpenThread>) -> bool {
        let number = thread.thread;
        thread.held().opened();
        self.turn_to(Some(thread));
        self.send(&FromClient::Open { thread: number })
    }

    pub fn leave(&self) -> bool {
        self.turn_to(None);
        self.send(&FromClient::Leave {})
    }

    pub fn look(&self, is_looking: bool) -> bool {
        self.send(&FromClient::Looking { is_looking })
    }

    pub fn older(&self) {
        if let Some(open) = self.present() {
            let before = open.held().wish_older();
            self.ask(&open, before);
        }
    }

    fn ask(&self, open: &OpenThread, before: Option<u64>) {
        let Some(before) = before else {
            return;
        };
        let thread = open.thread;
        if !self.send(&FromClient::Older { thread, before }) {
            open.held().not_sent();
        }
    }

    pub fn hear(&self, message: FromHost) -> Option<Told> {
        let open = self.present()?;
        let is_of_open = |thread: u64| thread == open.thread;
        let heard = match message {
            FromHost::Picture(picture) if is_of_open(picture.thread) => {
                Some(open.held().picture(picture))
            }
            FromHost::Changed { thread, changes } if is_of_open(thread) => {
                open.held().changed(changes)
            }
            FromHost::Earlier {
                thread,
                entries,
                has_earlier,
            } if is_of_open(thread) => open.held().earlier(entries, has_earlier),
            FromHost::NotOpen { thread, why } if is_of_open(thread) => {
                open.held().closed();
                return Some(Told::NotOpen { thread, why });
            }
            _ => None,
        };
        let Heard { news, older } = heard?;
        self.ask(&open, older);
        Some(Told::News(news))
    }
}
