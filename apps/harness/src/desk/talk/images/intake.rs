use std::fs::File;
use std::io::{self, Read};
use std::path::{MAIN_SEPARATOR, Path, PathBuf};

use image::ImageFormat;

use crate::store::images::{self, Refusal};
use crate::thread::ThreadId;
use crate::thread::mention;
use crate::thread::message::ImageFile;

pub const TOO_MANY: &str = "A message takes 20 images at most.";
const HEADER: u64 = 32;
const MOST_READ: u64 = 64 * 1024 * 1024 + 1;
const EXTENSIONS: [&str; 5] = ["png", "jpg", "jpeg", "gif", "webp"];

pub enum Source {
    Path(PathBuf),
    Bytes(Vec<u8>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Added {
    Image(ImageFile),
    Mention(String),
    Refused(String),
}

impl Added {
    pub fn file(&self) -> Option<&ImageFile> {
        match self {
            Self::Image(file) => Some(file),
            Self::Mention(_) | Self::Refused(_) => None,
        }
    }
}

pub fn looks_like_image(path: &Path) -> bool {
    let extension = path.extension().and_then(|extension| extension.to_str());
    extension.is_some_and(|written| {
        let known = |extension: &&str| extension.eq_ignore_ascii_case(written);
        EXTENSIONS.iter().any(known)
    })
}

fn read(path: &Path, most: u64) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?.take(most).read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn is_image(path: &Path) -> bool {
    let header = path.is_file().then(|| read(path, HEADER).ok()).flatten();
    let format = header.and_then(|header| image::guess_format(&header).ok());
    matches!(
        format,
        Some(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::Gif | ImageFormat::WebP)
    )
}

fn sentence(name: &str) -> String {
    let mut letters = name.chars();
    let first = letters.next().map(|first| first.to_uppercase().to_string());
    first.unwrap_or_default() + letters.as_str()
}

pub struct Rules {
    pub data: PathBuf,
    pub thread: ThreadId,
    pub folder: PathBuf,
    pub agent: String,
    pub takes_images: bool,
    pub room: usize,
}

impl Rules {
    pub fn take_in(&self, sources: Vec<Source>) -> Vec<Added> {
        let mut added: Vec<Added> = Vec::new();
        for source in sources {
            let taken = added.iter().filter_map(Added::file).count();
            added.push(self.add(source, taken < self.room));
        }
        added
    }

    fn add(&self, source: Source, has_room: bool) -> Added {
        if let Source::Path(path) = &source
            && !is_image(path)
        {
            return Added::Mention(mention::write(&self.named(path)));
        }
        if !self.takes_images {
            let agent = sentence(&self.agent);
            return Added::Refused(format!("{agent} does not take images."));
        }
        if !has_room {
            return Added::Refused(TOO_MANY.to_string());
        }
        let bytes = match source {
            Source::Bytes(bytes) => Ok(bytes),
            Source::Path(path) => {
                read(&path, MOST_READ).map_err(|e| Refusal::Unreadable(e.to_string()))
            }
        };
        let kept = bytes.and_then(|bytes| images::keep(&self.data, self.thread, &bytes));
        kept.map_or_else(|refusal| self.refused(refusal), Added::Image)
    }

    fn refused(&self, refusal: Refusal) -> Added {
        let agent = &self.agent;
        Added::Refused(match refusal {
            Refusal::NotAnImage => format!("This file is not an image {agent} takes."),
            Refusal::TooLarge => "The image is larger than 7.5 MB.".to_string(),
            Refusal::Unreadable(e) => format!("The image could not be added. {e}"),
        })
    }

    fn named(&self, path: &Path) -> String {
        let roots = [Some(self.folder.clone()), self.folder.canonicalize().ok()];
        let inside = roots.iter().flatten().find_map(|root| {
            let inside = path.strip_prefix(root).ok()?;
            (!inside.as_os_str().is_empty()).then_some(inside)
        });
        let named = inside.unwrap_or(path).to_string_lossy();
        named.replace(MAIN_SEPARATOR, "/")
    }
}
