use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use super::eyes::{Eyes, PageSource};
use super::follow::Found;
use super::keys::Keys;
use super::{Asked, Reading};
use crate::desk::aside;
use crate::pages::serve::Shelf;

const CHANGED: &str = "Changed since it was shown";
const SHOWN_COPY: &str = "The file is gone. This is the page as it was shown.";
const LAST_VERSION: &str = "The file is gone. This is its last version.";
const NO_COPY: &str = "This page is no longer on disk";

pub struct Subject {
    pub source: Option<PathBuf>,
    pub copy: Option<PathBuf>,
}

#[derive(Clone)]
pub enum Sight {
    Waiting,
    Document {
        address: String,
        note: Option<&'static str>,
    },
    Refused(String),
}

pub struct PageView {
    subject: Subject,
    sight: Sight,
    keys: Keys,
    stop: Arc<AtomicBool>,
}

impl Drop for PageView {
    fn drop(&mut self) {
        self.stop_following();
    }
}

impl PageView {
    pub fn new(subject: Subject, shelf: Shelf) -> Self {
        Self {
            subject,
            sight: Sight::Waiting,
            keys: Keys::on(shelf),
            stop: Arc::default(),
        }
    }

    pub fn source(&self) -> Option<&Path> {
        self.subject.source.as_deref()
    }

    pub fn sight(&self) -> &Sight {
        &self.sight
    }

    pub fn look(&mut self, folder: PathBuf, tell: impl FnMut(Found<Reading>) + Send + 'static) {
        self.stop_following();
        self.stop = Arc::default();
        let Some(source) = self.subject.source.clone() else {
            self.sight = self.copy(None);
            return;
        };
        let page = PageSource {
            asked: Asked {
                source,
                folder,
                copy: self.subject.copy.clone(),
            },
            shelf: self.keys.shelf.clone(),
        };
        let eyes = Eyes::new(page, self.stop.clone(), tell);
        aside("harness-follow", move || eyes.follow());
    }

    pub fn hear(&mut self, found: Found<Reading>) {
        self.sight = match found {
            Found::Read(reading) => self.read(*reading),
            Found::Gone => self.gone(),
            Found::Refused(text) => Sight::Refused(text),
        };
    }

    pub fn turn_to(&mut self, source: Option<PathBuf>, copy: PathBuf) {
        let copy = Some(copy);
        self.subject = Subject { source, copy };
    }

    pub fn rest(&self) {
        self.stop_following();
    }

    pub fn is_resting(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    fn stop_following(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }

    fn read(&mut self, reading: Reading) -> Sight {
        let Some((key, address)) = self.keys.shelf.open_live(reading.live) else {
            return self.gone();
        };
        self.keys.add(key);
        Sight::Document {
            address,
            note: reading.is_changed.then_some(CHANGED),
        }
    }

    fn copy(&self, note: Option<&'static str>) -> Sight {
        let copy = self.subject.copy.as_deref();
        match copy.and_then(|copy| self.keys.shelf.address_of(copy)) {
            Some(address) => Sight::Document { address, note },
            None => Sight::Refused(NO_COPY.into()),
        }
    }

    fn gone(&self) -> Sight {
        match (&self.subject, &self.sight) {
            (Subject { copy: None, .. }, Sight::Document { address, .. }) => Sight::Document {
                address: address.clone(),
                note: Some(LAST_VERSION),
            },
            (
                Subject {
                    source: Some(source),
                    copy: None,
                },
                _,
            ) => Sight::Refused(format!("{} was not found.", source.display())),
            _ => self.copy(Some(SHOWN_COPY)),
        }
    }
}
