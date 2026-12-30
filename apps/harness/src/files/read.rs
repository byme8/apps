use std::fs::{self, File};
use std::io::{self, ErrorKind, Read};
use std::path::Path;

const MOST: usize = 2 * 1024 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub struct Text {
    pub text: String,
    pub is_cut: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Unread {
    Missing,
    Folder,
    NotAFile,
    NotText,
    NotAllowed,
    Broken(String),
}

impl From<io::Error> for Unread {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            ErrorKind::NotFound => Self::Missing,
            ErrorKind::PermissionDenied => Self::NotAllowed,
            _ => Self::Broken(error.to_string()),
        }
    }
}

impl Unread {
    pub fn said(&self, name: &str) -> String {
        match self {
            Self::Missing => format!("{name} was not found."),
            Self::Folder => format!("{name} is a folder."),
            Self::NotAFile => format!("{name} is not a regular file, so it was not read."),
            Self::NotText => format!("{name} is not text, so it is not shown."),
            Self::NotAllowed => format!("Harness may not read {name}."),
            Self::Broken(why) => format!("{name} could not be read: {why}."),
        }
    }
}

fn text_of(mut bytes: Vec<u8>) -> Result<Text, Unread> {
    let is_cut = bytes.len() > MOST;
    bytes.truncate(MOST);
    if bytes.contains(&0) {
        return Err(Unread::NotText);
    }
    let text = String::from_utf8(bytes).or_else(|error| {
        let (why, mut bytes) = (error.utf8_error(), error.into_bytes());
        if !is_cut || why.error_len().is_some() {
            return Err(Unread::NotText);
        }
        bytes.truncate(why.valid_up_to());
        String::from_utf8(bytes).map_err(|_| Unread::NotText)
    });
    Ok(Text {
        text: text?,
        is_cut,
    })
}

pub fn read(path: &Path) -> Result<Text, Unread> {
    let about = fs::metadata(path)?;
    if about.is_dir() {
        return Err(Unread::Folder);
    }
    if !about.is_file() {
        return Err(Unread::NotAFile);
    }
    let mut bytes = Vec::new();
    let mut file = File::open(path)?.take(MOST as u64 + 1);
    file.read_to_end(&mut bytes)?;
    text_of(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_text_is_cut_between_two_characters() {
        let mut long = "a".repeat(MOST - 1);
        long.push_str("éé");
        let text = text_of(long.into_bytes()).expect("a text");
        assert!(text.is_cut);
        assert_eq!(text.text.len(), MOST - 1);
    }

    #[test]
    fn what_is_not_text_is_refused() {
        for bytes in [&b"a\0b"[..], &b"a\xffb"[..], &b"a\xc3"[..]] {
            assert_eq!(text_of(bytes.to_vec()), Err(Unread::NotText));
        }
    }
}
