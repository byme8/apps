use super::written;
use crate::link::beside::console::{Filled, Kind};
use crate::server::manual::Act;

fn file(filled: &Filled, at: usize) -> Result<String, String> {
    let file = written(filled, at)?.trim();
    let mut letters = file.chars();
    let is_name = letters.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if !is_name {
        return Err("Name the file with small letters, digits and dashes only.".to_string());
    }
    Ok(file.to_string())
}

pub fn act(filled: &Filled) -> Result<Act, String> {
    if filled.kind == Kind::ChangeSource {
        return Ok(Act::ChangeFile {
            file: file(filled, 0)?,
            html: written(filled, 1)?.to_string(),
        });
    }
    let title = written(filled, 0)?.trim().to_string();
    let is_from_file = filled.kind == Kind::PageFile;
    let file = is_from_file.then(|| file(filled, 1)).transpose()?;
    let html = written(filled, if is_from_file { 2 } else { 1 })?;
    Ok(Act::Page {
        title,
        html: html.to_string(),
        file,
    })
}
