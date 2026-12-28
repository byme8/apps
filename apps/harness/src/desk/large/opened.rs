use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::link::around::large::{Large, View};
use crate::link::scope::Scope;
use crate::pages::serve::Shelf;
use crate::pages::site::Site;

const KEPT_KEYS: usize = 2;

pub struct Open {
    pub number: u32,
    pub scope: Scope,
    pub title: String,
    pub what: What,
    pub view: View,
    pub round: u32,
    pub stop: Arc<AtomicBool>,
    pub keys: Keys,
}

pub enum What {
    Page {
        source: Option<PathBuf>,
        copy: PathBuf,
    },
    File {
        path: PathBuf,
    },
    Site(Site),
}

pub struct Keys {
    shelf: Shelf,
    keys: Vec<String>,
}

impl Keys {
    pub fn add(&mut self, key: String) {
        self.keys.push(key);
        while self.keys.len() > KEPT_KEYS {
            self.shelf.close(&self.keys.remove(0));
        }
    }

    fn close_all(&mut self) {
        for key in self.keys.drain(..) {
            self.shelf.close(&key);
        }
    }
}

impl Drop for Keys {
    fn drop(&mut self) {
        self.close_all();
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl What {
    fn path(&self) -> Option<&Path> {
        match self {
            Self::Page { source, .. } => source.as_deref(),
            Self::File { path } => Some(path),
            Self::Site(_) => None,
        }
    }

    fn waiting(&self, title: &str) -> View {
        let text = match self {
            Self::Site(site) => format!("Waiting for {}", site.name()),
            _ => format!("Opening {title}"),
        };
        View::Waiting { text }
    }
}

impl Open {
    pub fn new(number: u32, scope: Scope, (title, what): (String, What), shelf: Shelf) -> Self {
        Self {
            number,
            scope,
            view: what.waiting(&title),
            title,
            what,
            round: 0,
            stop: Arc::default(),
            keys: Keys {
                shelf,
                keys: Vec::new(),
            },
        }
    }

    pub fn begin_again(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.stop = Arc::default();
        self.round += 1;
        if let What::Site(_) = &self.what {
            self.keys.close_all();
            self.view = self.what.waiting(&self.title);
        }
    }

    pub fn large(&self) -> Large {
        Large {
            number: self.number,
            thread: self.scope.thread,
            title: self.title.clone(),
            path: self.what.path().map(|path| path.display().to_string()),
            view: self.view.clone(),
        }
    }
}
