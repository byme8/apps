use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::pages::pack::{MOST, Packer, Way, address, is_hidden, mime_beside_a_page, read_up_to};
use crate::pages::serve::Place;

const HTML: &str = "text/html; charset=utf-8";

pub struct Live {
    pub place: Place,
    pub roots: Vec<PathBuf>,
    pub open: Option<PathBuf>,
    pub named: BTreeSet<PathBuf>,
    pub document: PathBuf,
    pub html: String,
    pub is_closed: AtomicBool,
}

pub enum Served {
    Document,
    File { mime: &'static str, bytes: Vec<u8> },
}

impl Served {
    pub fn mime(&self) -> &'static str {
        match self {
            Self::Document => HTML,
            Self::File { mime, .. } => mime,
        }
    }

    pub fn is_shared(&self) -> bool {
        let mime = self.mime();
        mime == "text/javascript" || mime.starts_with("font/")
    }
}

impl Live {
    pub fn address(&self) -> Option<String> {
        address::of(&self.place.prefix, &self.roots, &self.document)
    }

    fn may_give(&self, root: &Path, path: &Path) -> bool {
        let is_open = self
            .open
            .as_ref()
            .is_some_and(|folder| path.starts_with(folder));
        let is_plain = path
            .strip_prefix(root)
            .is_ok_and(|inside| !is_hidden(inside));
        is_plain && (is_open || self.named.contains(path))
    }

    pub fn close(&self) {
        self.is_closed.store(true, Ordering::Relaxed);
    }

    pub fn file(&self, asked: &str) -> Option<Served> {
        if self.is_closed.load(Ordering::Relaxed) {
            return None;
        }
        let (at, path) = address::read(asked, &self.roots)?;
        if path == self.document {
            return Some(Served::Document);
        }
        let path = path.canonicalize().ok()?;
        if !self.may_give(self.roots.get(at)?, &path) {
            return None;
        }
        let mime = mime_beside_a_page(&path)?;
        let bytes = read_up_to(&path, MOST).ok()?;
        let bytes = if mime == "text/css" {
            self.rewritten(&bytes, &path)
        } else {
            bytes
        };
        Some(Served::File { mime, bytes })
    }

    fn rewritten(&self, css: &[u8], path: &Path) -> Vec<u8> {
        let base = path.parent().unwrap_or(path).to_path_buf();
        let way = Way::Address {
            prefix: self.place.prefix.clone(),
        };
        let mut packer = Packer::new(base.clone(), self.roots.clone(), way, &self.is_closed);
        let css = String::from_utf8_lossy(css);
        packer.css(&css, &base, 0).into_bytes()
    }
}
