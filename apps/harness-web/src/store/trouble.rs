use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use flume::{Receiver, Sender};

use crate::thread::ThreadId;

#[derive(Clone, PartialEq, Eq)]
pub struct Unsaved {
    pub thread: ThreadId,
    pub what: String,
    pub why: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doing {
    Opening,
    Erasing,
}

impl Doing {
    pub fn said(self) -> &'static str {
        match self {
            Self::Opening => "Harness is opening its saved threads.",
            Self::Erasing => {
                "Harness is erasing removed conversations. Threads open when that is done."
            }
        }
    }
}

#[derive(Default)]
struct Told {
    said: Option<String>,
    unerased: Option<String>,
    unshrunk: Option<String>,
    notices: Vec<String>,
    unsaved: Vec<Unsaved>,
    doing: Option<(Doing, Instant)>,
    is_off: bool,
}

pub struct Trouble {
    told: Mutex<Told>,
    changed: Sender<()>,
}

impl Trouble {
    pub fn new() -> (Arc<Self>, Receiver<()>) {
        let (changed, troubles) = flume::bounded(1);
        let trouble = Self {
            told: Mutex::default(),
            changed,
        };
        (Arc::new(trouble), troubles)
    }

    fn told(&self) -> MutexGuard<'_, Told> {
        self.told.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn change(&self) {
        let _ = self.changed.try_send(());
    }

    pub fn set(&self, trouble: Option<String>) {
        let mut told = self.told();
        if told.said != trouble {
            told.said = trouble;
            self.change();
        }
    }

    pub fn set_unerased(&self, trouble: Option<String>) {
        let mut told = self.told();
        if told.unerased != trouble {
            told.unerased = trouble;
            self.change();
        }
    }

    pub fn set_unshrunk(&self, trouble: Option<String>) {
        let mut told = self.told();
        if told.unshrunk != trouble {
            told.unshrunk = trouble;
            self.change();
        }
    }

    pub fn set_doing(&self, doing: Option<Doing>) {
        self.told().doing = doing.map(|doing| (doing, Instant::now()));
        self.change();
    }

    pub fn notice(&self, notice: String) {
        self.told().notices.push(notice);
        self.change();
    }

    pub fn not_saved(&self, unsaved: Unsaved) {
        let mut told = self.told();
        if !told.unsaved.contains(&unsaved) {
            told.unsaved.push(unsaved);
            self.change();
        }
    }

    pub fn set_off(&self) {
        self.told().is_off = true;
    }

    pub fn is_saving(&self) -> bool {
        let told = self.told();
        !told.is_off && told.said.is_none()
    }

    pub fn said(&self) -> Option<String> {
        self.told().said.clone()
    }

    pub fn doing(&self) -> Option<(Doing, Duration)> {
        let doing = self.told().doing;
        doing.map(|(doing, since)| (doing, since.elapsed()))
    }

    pub fn notices(&self) -> Vec<String> {
        let told = self.told();
        let lasting = told.unerased.iter().chain(&told.unshrunk);
        told.notices.iter().chain(lasting).cloned().collect()
    }

    pub fn unsaved(&self) -> Vec<Unsaved> {
        self.told().unsaved.clone()
    }
}
