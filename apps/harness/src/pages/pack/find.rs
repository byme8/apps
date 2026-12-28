use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use percent_encoding::percent_decode_str;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Picture,
    Style,
    Script,
    PictureOrFont,
}

const PICTURES: [(&str, &str); 9] = [
    ("png", "image/png"),
    ("jpg", "image/jpeg"),
    ("jpeg", "image/jpeg"),
    ("gif", "image/gif"),
    ("webp", "image/webp"),
    ("avif", "image/avif"),
    ("svg", "image/svg+xml"),
    ("ico", "image/x-icon"),
    ("bmp", "image/bmp"),
];
const FONTS: [(&str, &str); 4] = [
    ("woff2", "font/woff2"),
    ("woff", "font/woff"),
    ("ttf", "font/ttf"),
    ("otf", "font/otf"),
];
const STYLES: [(&str, &str); 1] = [("css", "text/css")];
const SCRIPTS: [(&str, &str); 2] = [("js", "text/javascript"), ("mjs", "text/javascript")];

impl Kind {
    fn mime(self, path: &Path) -> Option<&'static str> {
        let ending = path.extension()?.to_str()?.to_ascii_lowercase();
        let known: Vec<(&str, &'static str)> = match self {
            Self::Picture => PICTURES.to_vec(),
            Self::Style => STYLES.to_vec(),
            Self::Script => SCRIPTS.to_vec(),
            Self::PictureOrFont => PICTURES.into_iter().chain(FONTS).collect(),
        };
        let found = known.into_iter().find(|(known, _)| *known == ending);
        found.map(|(_, mime)| mime)
    }

    fn name(self) -> &'static str {
        match self {
            Self::Picture => "a picture",
            Self::Style => "a style sheet",
            Self::Script => "a script",
            Self::PictureOrFont => "a picture or a font",
        }
    }
}

pub struct Found {
    pub path: PathBuf,
    pub mime: &'static str,
}

pub fn mime_beside_a_page(path: &Path) -> Option<&'static str> {
    let kinds = [Kind::PictureOrFont, Kind::Style, Kind::Script];
    kinds.into_iter().find_map(|kind| kind.mime(path))
}

fn has_scheme(reference: &str) -> bool {
    let Some((scheme, _)) = reference.split_once(':') else {
        return false;
    };
    let is_letter = |c: char| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.');
    scheme.starts_with(|c: char| c.is_ascii_alphabetic()) && scheme.chars().all(is_letter)
}

pub fn local(reference: &str) -> Option<PathBuf> {
    let reference = reference.trim();
    let (path, is_file) = match reference.get(..5) {
        Some(scheme) if scheme.eq_ignore_ascii_case("file:") => {
            let path = &reference[5..];
            let path = path.strip_prefix("//").unwrap_or(path);
            (path.strip_prefix("localhost").unwrap_or(path), true)
        }
        _ => (reference, false),
    };
    let is_elsewhere = path.is_empty()
        || path.starts_with('#')
        || !is_file && (path.starts_with("//") || has_scheme(path));
    if is_elsewhere {
        return None;
    }
    let path = path.split(['?', '#']).next().unwrap_or_default();
    let path = percent_decode_str(path).decode_utf8_lossy();
    Some(PathBuf::from(path.as_ref()))
}

pub fn is_hidden(path: &Path) -> bool {
    let mut parts = path.components();
    parts.any(|part| part.as_os_str().to_string_lossy().starts_with('.'))
}

pub fn read_up_to(path: &Path, most: usize) -> Result<Vec<u8>, String> {
    let about = fs::metadata(path).map_err(|e| e.to_string())?;
    if !about.is_file() {
        return Err("it is not a file".into());
    }
    let mut bytes = Vec::new();
    let file = fs::File::open(path).map_err(|e| e.to_string())?;
    let mut file = file.take(most as u64 + 1);
    file.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() > most {
        return Err("it is too big: a page may take 10 MB of files".into());
    }
    Ok(bytes)
}

pub fn find(roots: &[PathBuf], base: &Path, named: &Path, kind: Kind) -> Result<Found, String> {
    let Ok(path) = base.join(named).canonicalize() else {
        return Err("it was not found".into());
    };
    let Some(inside) = roots.iter().find_map(|root| path.strip_prefix(root).ok()) else {
        return Err("it lies outside the folder of the page and of the thread".into());
    };
    if is_hidden(inside) {
        return Err("it is hidden or in a hidden folder".into());
    }
    let mime = kind
        .mime(&path)
        .ok_or_else(|| format!("it is not {}", kind.name()))?;
    Ok(Found { path, mime })
}
