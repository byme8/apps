use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};

use super::serve::{Answer, random_key};
use crate::store::images;
use crate::thread::message::ImageFile;

const SMALL: &str = "small";
const SMALL_HEIGHT: u32 = 320;
const FOREVER: &str = "private, max-age=31536000, immutable";

#[derive(Clone)]
pub struct Pictures {
    prefix: String,
    key: String,
    folder: PathBuf,
}

fn kind(name: &str) -> &'static str {
    match name.rsplit('.').next() {
        Some("jpg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        _ => "image/png",
    }
}

fn small(bytes: &[u8]) -> Option<Vec<u8>> {
    let reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format();
    let reader = reader.ok()?;
    let format = reader.format()?;
    let mut decoder = reader.into_decoder().ok()?;
    let turned = decoder.orientation().ok()?;
    if format == ImageFormat::Gif {
        return None;
    }
    let mut picture = DynamicImage::from_decoder(decoder).ok()?;
    picture.apply_orientation(turned);
    if picture.height() <= SMALL_HEIGHT {
        return None;
    }
    let mut written = Cursor::new(Vec::new());
    let picture = picture.thumbnail(u32::MAX, SMALL_HEIGHT);
    picture.write_to(&mut written, ImageFormat::Png).ok()?;
    Some(written.into_inner())
}

impl Pictures {
    pub fn in_data(prefix: &str, data: &Path) -> Self {
        Self {
            prefix: prefix.to_string(),
            key: random_key(),
            folder: images::folder_in(data),
        }
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    pub fn address_of(&self, image: &ImageFile) -> String {
        format!("{}{}/{}", self.prefix, self.key, image.0)
    }

    fn read(&self, path: &str) -> Option<(&'static str, Vec<u8>)> {
        let (key, name) = path.split_once('/')?;
        let is_known = key == self.key && images::is_ours(name);
        let bytes = is_known.then(|| fs::read(self.folder.join(name)).ok());
        Some((kind(name), bytes??))
    }

    pub fn answer(&self, path: &str, query: Option<&str>) -> Answer {
        let Some((kind, bytes)) = self.read(path) else {
            return Answer {
                status: 404,
                headers: vec![("Cache-Control", "no-store".into())],
                body: Vec::new(),
            };
        };
        let made = (query == Some(SMALL)).then(|| small(&bytes)).flatten();
        let kind = if made.is_some() { "image/png" } else { kind };
        Answer {
            status: 200,
            headers: vec![
                ("Content-Type", kind.into()),
                ("X-Content-Type-Options", "nosniff".into()),
                ("Cache-Control", FOREVER.into()),
            ],
            body: made.unwrap_or(bytes),
        }
    }
}

#[cfg(test)]
mod tests;
