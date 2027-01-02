pub mod eyes;
pub mod follow;
pub mod keys;
pub mod live;
#[cfg(test)]
mod tests;
pub mod view;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use crate::pages::pack::source::{Document, Unread, read_file};
use crate::pages::pack::{Packer, Way, html, pack};
use crate::pages::serve::Place;
use crate::server::harness_call::ShownPage;
use live::Live;

#[derive(Clone)]
pub struct Asked {
    pub source: PathBuf,
    pub folder: PathBuf,
    pub copy: Option<PathBuf>,
}

pub struct Reading {
    pub live: Live,
    pub is_changed: bool,
    pub watched: BTreeSet<PathBuf>,
}

impl Asked {
    pub fn path(&self) -> PathBuf {
        self.folder.join(&self.source)
    }

    fn differs(&self, is_given_up: &AtomicBool) -> bool {
        let copy = self.copy.as_ref().and_then(|copy| fs::read(copy).ok());
        let Some(copy) = copy else {
            return false;
        };
        let page = ShownPage {
            title: String::new(),
            html: None,
            path: Some(self.source.display().to_string()),
            pin: false,
        };
        pack(&page, &self.folder, is_given_up).is_ok_and(|now| now.html.as_bytes() != copy)
    }
}

fn roots_of(document: &Path, folder: &Path) -> (PathBuf, Vec<PathBuf>, Option<PathBuf>) {
    let base = document.parent().unwrap_or(folder).to_path_buf();
    let thread = folder.canonicalize().ok();
    match thread {
        Some(thread) if base.starts_with(&thread) => (base.clone(), vec![thread], Some(base)),
        thread => {
            let roots = std::iter::once(base.clone()).chain(thread);
            (base, roots.collect(), None)
        }
    }
}

pub fn read(asked: &Asked, place: Place, is_given_up: &AtomicBool) -> Result<Reading, Unread> {
    let Document { html, path, source } = read_file(&asked.source, &asked.folder)?;
    let (base, roots, open) = roots_of(&path, &asked.folder);
    let way = Way::Address {
        prefix: place.prefix.clone(),
    };
    let mut packer = Packer::new(base, roots.clone(), way, is_given_up);
    let broken = |why| Unread::Broken(source, why);
    let html = html::packed(&html, &mut packer).map_err(broken)?;
    let named = packer.named;
    let missing = packer.missing.into_iter();
    Ok(Reading {
        watched: named.iter().cloned().chain(missing).collect(),
        is_changed: asked.differs(is_given_up),
        live: Live {
            place,
            roots,
            open,
            named,
            document: path,
            html,
            is_closed: AtomicBool::new(false),
        },
    })
}
