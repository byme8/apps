pub mod address;
mod css;
mod find;
pub mod html;
pub mod source;
#[cfg(test)]
mod tests;
pub mod words;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use crate::server::harness_call::ShownPage;
pub use find::local;
use find::{Found, Kind, find};
pub use find::{is_hidden, mime_beside_a_page, read_up_to};
use source::{Unread, read_file};

pub const MOST: usize = 10 * 1024 * 1024;
const DEEPEST: usize = 8;
const ONE_OF_BOTH: &str = "Give the page as html or as path, and not both.";
const EMPTY: &str = "The page is empty, so nothing was shown.";
const GIVEN_UP: &str = "The page was given up.";

pub struct Packed {
    pub html: String,
    pub source: Option<PathBuf>,
    pub left_out: Vec<String>,
}

pub enum Way {
    Data,
    Address { prefix: String },
}

pub struct Packer<'a> {
    pub base: PathBuf,
    pub roots: Vec<PathBuf>,
    pub way: Way,
    pub room: usize,
    pub left_out: BTreeMap<String, String>,
    pub named: BTreeSet<PathBuf>,
    pub missing: BTreeSet<PathBuf>,
    pub is_given_up: &'a AtomicBool,
}

impl<'a> Packer<'a> {
    pub fn new(base: PathBuf, roots: Vec<PathBuf>, way: Way, is_given_up: &'a AtomicBool) -> Self {
        Self {
            base,
            roots,
            way,
            room: MOST,
            left_out: BTreeMap::new(),
            named: BTreeSet::new(),
            missing: BTreeSet::new(),
            is_given_up,
        }
    }

    fn has_given_up(&self) -> bool {
        self.is_given_up.load(Ordering::Relaxed)
    }

    fn left_out(&mut self, named: &str, why: &str) {
        let named: String = named.chars().take(200).collect();
        self.left_out.insert(named, why.to_string());
    }

    fn linked(&mut self, named: &str, base: &Path, kind: Kind, depth: usize) -> Option<String> {
        let path = local(named)?;
        if self.has_given_up() {
            return None;
        }
        if depth > DEEPEST {
            self.left_out(named, "style sheets load each other too deep");
            return None;
        }
        let found = match find(&self.roots, base, &path, kind) {
            Ok(found) => found,
            Err(why) => {
                self.miss(&base.join(path));
                self.left_out(named, &why);
                return None;
            }
        };
        match &self.way {
            Way::Data => match self.data(found, base, depth) {
                Ok(data) => Some(data),
                Err(why) => {
                    self.left_out(named, &why);
                    None
                }
            },
            Way::Address { prefix } => {
                let address = address::of(prefix, &self.roots, &found.path)?;
                self.names(found, base, depth);
                Some(address + &address::rest_of(named))
            }
        }
    }

    fn miss(&mut self, path: &Path) {
        let folder = path.parent().and_then(|folder| folder.canonicalize().ok());
        let is_ours = |folder: &PathBuf| self.roots.iter().any(|root| folder.starts_with(root));
        if folder.filter(is_ours).is_some() && !path.exists() {
            self.missing.insert(path.to_path_buf());
        }
    }

    fn data(&mut self, found: Found, base: &Path, depth: usize) -> Result<String, String> {
        let bytes = read_up_to(&found.path, self.room)?;
        self.room -= bytes.len();
        let bytes = if found.mime == "text/css" {
            let css = String::from_utf8_lossy(&bytes).into_owned();
            let folder = found.path.parent().unwrap_or(base).to_path_buf();
            self.css(&css, &folder, depth + 1).into_bytes()
        } else {
            bytes
        };
        Ok(format!(
            "data:{};base64,{}",
            found.mime,
            STANDARD.encode(bytes)
        ))
    }

    fn names(&mut self, found: Found, base: &Path, depth: usize) {
        let is_new = self.named.insert(found.path.clone());
        if !is_new || found.mime != "text/css" {
            return;
        }
        if let Ok(css) = read_up_to(&found.path, self.room) {
            self.room -= css.len();
            let folder = found.path.parent().unwrap_or(base).to_path_buf();
            self.css(&String::from_utf8_lossy(&css), &folder, depth + 1);
        }
    }
}

struct Document {
    html: String,
    source: Option<PathBuf>,
    base: PathBuf,
}

fn document(asked: &ShownPage, folder: &Path) -> Result<Document, String> {
    let document = match (&asked.html, &asked.path) {
        (Some(html), None) => Document {
            html: html.clone(),
            source: None,
            base: folder.to_path_buf(),
        },
        (None, Some(path)) => {
            let read = read_file(Path::new(path), folder).map_err(|e| e.to_agent())?;
            Document {
                base: read.path.parent().unwrap_or(folder).to_path_buf(),
                html: read.html,
                source: Some(read.source),
            }
        }
        _ => return Err(ONE_OF_BOTH.into()),
    };
    if document.html.trim().is_empty() {
        return Err(EMPTY.into());
    }
    if document.html.len() > MOST {
        return Err(Unread::TooBig.to_agent());
    }
    Ok(document)
}

pub fn pack(asked: &ShownPage, folder: &Path, is_given_up: &AtomicBool) -> Result<Packed, String> {
    let Document { html, source, base } = document(asked, folder)?;
    let roots = [&base, folder].map(|root| root.canonicalize().ok());
    let roots = roots.into_iter().flatten().collect();
    let mut packer = Packer::new(base, roots, Way::Data, is_given_up);
    let html = html::packed(&html, &mut packer)?;
    if is_given_up.load(Ordering::Relaxed) {
        return Err(GIVEN_UP.into());
    }
    let left_out = packer.left_out.into_iter();
    Ok(Packed {
        html,
        source,
        left_out: left_out
            .map(|(named, why)| format!("{named}: {why}"))
            .collect(),
    })
}
