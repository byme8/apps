use std::ops::Range;
use std::path::Path;
use std::sync::Arc;

use gpui::{Image, ImageFormat};
use ui_kit_gpui::diff_view::{PreparedDiff, StyleSpan, prepare};
use ui_kit_gpui::theme::{SyntaxRole, syntax};

use super::diff_cache::{self, Fetched};
use super::diff_save::Disk;
pub use super::held::HeldBytes;
use crate::git::content::{self, FileContent};
use crate::syntax as lang;

pub use crate::git::content::MAX_BYTES;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Source {
    Empty,
    Rev { rev: String, path: String },
    Blob(String),
    Index(String),
    Work(String),
    Held(HeldBytes),
    Missing(&'static str),
}

pub type Roles = Vec<Vec<(Range<usize>, SyntaxRole)>>;

#[derive(Clone)]
pub enum Loaded {
    Text {
        prepared: PreparedDiff,
        old_roles: Roles,
        new_roles: Roles,
        disk: Option<Disk>,
    },
    Image {
        pair: ImagePair,
        text: Option<Box<Loaded>>,
    },
    Note(String),
}

#[derive(Clone)]
pub struct ImagePair {
    pub old: Option<(Arc<Image>, u64)>,
    pub new: Option<(Arc<Image>, u64)>,
}

pub fn image_format(path: &str) -> Option<ImageFormat> {
    let ext = Path::new(path).extension()?.to_str()?.to_ascii_lowercase();
    Some(match ext.as_str() {
        "png" => ImageFormat::Png,
        "jpg" | "jpeg" => ImageFormat::Jpeg,
        "webp" => ImageFormat::Webp,
        "gif" => ImageFormat::Gif,
        "svg" => ImageFormat::Svg,
        "bmp" => ImageFormat::Bmp,
        "tif" | "tiff" => ImageFormat::Tiff,
        "ico" => ImageFormat::Ico,
        "pbm" | "pgm" | "ppm" | "pnm" => ImageFormat::Pnm,
        _ => return None,
    })
}

fn image(format: ImageFormat, c: &Option<FileContent>) -> Option<(Arc<Image>, u64)> {
    c.as_ref().map(|c| {
        let size = c.bytes.len() as u64;
        (Arc::new(Image::from_bytes(format, c.bytes.clone())), size)
    })
}

fn size(repo: &Path, source: &Source) -> Result<Option<u64>, String> {
    match source {
        Source::Empty => Ok(None),
        Source::Rev { rev, path } if !content::file_exists_at(repo, rev, path) => Ok(None),
        Source::Rev { rev, path } => content::size_at(repo, rev, path)
            .map(Some)
            .map_err(|e| e.message),
        Source::Blob(id) => content::blob_size(repo, id)
            .map(Some)
            .map_err(|e| e.message),
        Source::Index(path) if !content::index_exists(repo, path) => Ok(None),
        Source::Index(path) => content::index_size(repo, path)
            .map(Some)
            .map_err(|e| e.message),
        Source::Work(path) => Ok(content::worktree_size(repo, path)),
        Source::Held(held) => Ok(Some(held.bytes.len() as u64)),
        Source::Missing(_) => Ok(None),
    }
}

fn fetch(repo: &Path, source: &Source, size: Option<u64>) -> Result<Option<FileContent>, String> {
    match (source, size) {
        (_, None) | (Source::Empty | Source::Missing(_), _) => Ok(None),
        (Source::Held(held), _) => Ok(Some(content::wrap(held.bytes.to_vec()))),
        (Source::Rev { rev, path }, _) => content::file_at(repo, rev, path)
            .map(Some)
            .map_err(|e| e.message),
        (Source::Blob(id), _) => content::blob(repo, id).map(Some).map_err(|e| e.message),
        (Source::Index(path), _) => content::index_file(repo, path)
            .map(Some)
            .map_err(|e| e.message),
        (Source::Work(path), _) => content::worktree_file(repo, path)
            .map(Some)
            .map_err(|e| e.message),
    }
}

type Pair = (Option<FileContent>, Option<FileContent>);

fn read(repo: &Path, old: &Source, new: &Source) -> Result<Pair, String> {
    for (side, name) in [(old, "before"), (new, "after")] {
        if let Source::Missing(reason) = side {
            return Err(format!(
                "The file as it was {name} this step was not kept: {reason}."
            ));
        }
    }
    let read_error = |e: String| format!("The file could not be read: {e}");
    let (old_size, new_size) = (
        size(repo, old).map_err(read_error)?,
        size(repo, new).map_err(read_error)?,
    );
    if [old_size, new_size]
        .iter()
        .any(|s| s.is_some_and(|n| n > MAX_BYTES))
    {
        return Err("This file is larger than 5 MB, so its changes are not shown.".into());
    }
    Ok((
        fetch(repo, old, old_size).map_err(read_error)?,
        fetch(repo, new, new_size).map_err(read_error)?,
    ))
}

fn text(c: Option<FileContent>) -> String {
    c.and_then(|c| c.text()).unwrap_or_default()
}

pub fn load(repo: &Path, old: &Source, new: &Source, path: &str) -> Fetched {
    let source = new;
    let (old, new) = match read(repo, old, new) {
        Ok(sides) => sides,
        Err(note) => return Fetched::note(note),
    };
    let disk = editable(repo, source, &new);
    let (stamp, bytes) = diff_cache::measure(&old, &new, disk);
    let loaded = build(old, new, path, disk);
    Fetched {
        loaded,
        stamp,
        bytes,
    }
}

fn build(
    old: Option<FileContent>,
    new: Option<FileContent>,
    path: &str,
    disk: Option<Disk>,
) -> Loaded {
    let is_text = |c: &Option<FileContent>| c.as_ref().is_none_or(|c| !c.binary);
    if let Some(format) =
        image_format(path).filter(|f| *f == ImageFormat::Svg || !(is_text(&old) && is_text(&new)))
    {
        let pair = ImagePair {
            old: image(format, &old),
            new: image(format, &new),
        };
        let text = (format == ImageFormat::Svg).then(|| Box::new(text_diff(old, new, path, disk)));
        return Loaded::Image { pair, text };
    }
    if [&old, &new]
        .iter()
        .any(|s| s.as_ref().is_some_and(|c| c.binary))
    {
        return Loaded::Note("Binary file. There is no text to compare.".into());
    }
    text_diff(old, new, path, disk)
}

fn editable(repo: &Path, source: &Source, new: &Option<FileContent>) -> Option<Disk> {
    let new = new.as_ref()?;
    match source {
        Source::Work(_) => Disk::of(&new.bytes),
        Source::Index(path) => match content::unstaged(repo, path) {
            Ok(false) => content::worktree_file(repo, path)
                .ok()
                .and_then(|work| Disk::of(&work.bytes)),
            _ => None,
        },
        _ => None,
    }
}

fn text_diff(
    old: Option<FileContent>,
    new: Option<FileContent>,
    path: &str,
    disk: Option<Disk>,
) -> Loaded {
    let (old, new) = (text(old), text(new));
    let language = lang::language_for_path(Path::new(path));
    let roles = |t: &str| language.map(|l| lang::highlight(l, t)).unwrap_or_default();
    let (old_roles, new_roles) = (roles(&old), roles(&new));
    Loaded::Text {
        prepared: prepare(&old, &new),
        old_roles,
        new_roles,
        disk,
    }
}

pub fn highlight(path: &str, text: &str) -> Roles {
    lang::language_for_path(Path::new(path))
        .map(|l| lang::highlight(l, text))
        .unwrap_or_default()
}

pub fn spans(roles: &[Vec<(Range<usize>, SyntaxRole)>]) -> Vec<Vec<StyleSpan>> {
    roles
        .iter()
        .map(|line| {
            line.iter()
                .map(|(range, role)| StyleSpan {
                    range: range.clone(),
                    color: syntax(*role),
                })
                .collect()
        })
        .collect()
}
