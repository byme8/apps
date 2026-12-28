use std::path::{Path, PathBuf};

use super::MOST;
use super::find::{is_hidden, read_up_to};

#[derive(Debug, PartialEq, Eq)]
pub enum Unread {
    Missing(PathBuf),
    NotHtml,
    Hidden,
    TooBig,
    Broken(PathBuf, String),
}

impl Unread {
    pub fn to_agent(&self) -> String {
        match self {
            Self::Missing(path) => {
                format!("{} was not found, so nothing was shown.", path.display())
            }
            Self::NotHtml => "The path must name an .html file.".into(),
            Self::Hidden => "The file is hidden or in a hidden folder, so it was not shown. Give the page as html.".into(),
            Self::TooBig => "The page is bigger than 10 MB, so it was not shown.".into(),
            Self::Broken(path, why) => format!("{} was not shown: {why}.", path.display()),
        }
    }

    pub fn to_user(&self) -> String {
        match self {
            Self::Missing(path) => format!("{} was not found.", path.display()),
            Self::Hidden => "The file is hidden or in a hidden folder.".into(),
            Self::TooBig => "The page is bigger than 10 MB.".into(),
            Self::NotHtml | Self::Broken(..) => self.to_agent(),
        }
    }
}

pub struct Document {
    pub html: String,
    pub path: PathBuf,
    pub source: PathBuf,
}

fn is_html(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("html"))
}

fn has_hidden(path: &Path) -> bool {
    let parts = path.components().map(|part| part.as_os_str());
    let parts = parts.filter(|part| *part != "." && *part != "..");
    parts.map(Path::new).any(is_hidden)
}

pub fn read_file(named: &Path, folder: &Path) -> Result<Document, Unread> {
    let given = folder.join(named);
    let path = given
        .canonicalize()
        .map_err(|_| Unread::Missing(given.clone()))?;
    if !(is_html(&given) && is_html(&path)) {
        return Err(Unread::NotHtml);
    }
    let source = std::path::absolute(&given).unwrap_or(given);
    if has_hidden(&source) || has_hidden(&path) {
        return Err(Unread::Hidden);
    }
    if path.metadata().is_ok_and(|about| about.len() > MOST as u64) {
        return Err(Unread::TooBig);
    }
    let html = read_up_to(&path, MOST).map_err(|why| Unread::Broken(source.clone(), why))?;
    Ok(Document {
        html: String::from_utf8_lossy(&html).into_owned(),
        path,
        source,
    })
}
