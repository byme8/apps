use std::fs::{self, OpenOptions};
use std::io::{self, Cursor, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, ImageFormat, ImageReader};

use crate::state_file;
use crate::thread::ThreadId;
use crate::thread::message::ImageFile;

pub const FOLDER: &str = "images";
const MAX_SIDE: u32 = 2000;
const MAX_BYTES: usize = 7_500_000;
const MAX_INPUT: usize = 64 * 1024 * 1024;
pub const MOST_READ: usize = MAX_INPUT + 1;
const JPEG_QUALITY: u8 = 85;

static LAST_COUNTER: Mutex<u64> = Mutex::new(0);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    NotAnImage,
    TooLarge,
    Unreadable(String),
}

pub fn folder_in(data: &Path) -> PathBuf {
    data.join(FOLDER)
}

pub(crate) fn is_ours(name: &str) -> bool {
    let Some((stem, ext)) = name.rsplit_once('.') else {
        return false;
    };
    let Some((thread, counter)) = stem.split_once('-') else {
        return false;
    };
    let digits = |s: &str| !s.is_empty() && s.len() <= 20 && s.bytes().all(|b| b.is_ascii_digit());
    digits(thread) && digits(counter) && matches!(ext, "png" | "jpg" | "gif" | "webp")
}

pub(super) fn all_in(data: &Path) -> Vec<ImageFile> {
    let Ok(entries) = fs::read_dir(folder_in(data)) else {
        return Vec::new();
    };
    let names = entries
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok());
    names.filter(|name| is_ours(name)).map(ImageFile).collect()
}

pub fn keep(folder: &Path, thread: ThreadId, bytes: &[u8]) -> Result<ImageFile, Refusal> {
    if bytes.len() > MAX_INPUT {
        return Err(Refusal::TooLarge);
    }
    let (format, image) = decode(bytes)?;
    let (data, ext) = prepared(bytes, format, &image)?;
    let images = folder_in(folder);
    state_file::private_dir(&images).map_err(|e| Refusal::Unreadable(e.to_string()))?;
    store(&images, thread, &data, ext)
}

fn decode(bytes: &[u8]) -> Result<(ImageFormat, DynamicImage), Refusal> {
    let reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| Refusal::Unreadable(e.to_string()))?;
    let format = match reader.format() {
        Some(
            format @ (ImageFormat::Png
            | ImageFormat::Jpeg
            | ImageFormat::Gif
            | ImageFormat::WebP
            | ImageFormat::Tiff),
        ) => format,
        _ => return Err(Refusal::NotAnImage),
    };
    let image = reader.decode().map_err(|_| Refusal::NotAnImage)?;
    Ok((format, image))
}

fn extension(format: ImageFormat) -> &'static str {
    match format {
        ImageFormat::Jpeg => "jpg",
        ImageFormat::Gif => "gif",
        ImageFormat::WebP => "webp",
        _ => "png",
    }
}

fn prepared(
    bytes: &[u8],
    format: ImageFormat,
    image: &DynamicImage,
) -> Result<(Vec<u8>, &'static str), Refusal> {
    let is_taken = format != ImageFormat::Tiff;
    let big = bytes.len() > MAX_BYTES;
    if format == ImageFormat::Gif {
        if big {
            return Err(Refusal::TooLarge);
        }
        return Ok((bytes.to_vec(), "gif"));
    }
    let wide = image.width().max(image.height()) > MAX_SIDE;
    if is_taken && !big && !wide {
        return Ok((bytes.to_vec(), extension(format)));
    }
    let scaled = if wide {
        image.resize(MAX_SIDE, MAX_SIDE, FilterType::Lanczos3)
    } else {
        image.clone()
    };
    let mut png = Cursor::new(Vec::new());
    scaled
        .write_to(&mut png, ImageFormat::Png)
        .map_err(|e| Refusal::Unreadable(e.to_string()))?;
    let png = png.into_inner();
    if png.len() <= MAX_BYTES {
        return Ok((png, "png"));
    }
    let mut jpeg = Vec::new();
    DynamicImage::ImageRgb8(scaled.to_rgb8())
        .write_with_encoder(JpegEncoder::new_with_quality(&mut jpeg, JPEG_QUALITY))
        .map_err(|e| Refusal::Unreadable(e.to_string()))?;
    if jpeg.len() > MAX_BYTES {
        return Err(Refusal::TooLarge);
    }
    Ok((jpeg, "jpg"))
}

fn counter_of(name: &str) -> Option<u64> {
    let (stem, _) = name.rsplit_once('.').filter(|_| is_ours(name))?;
    stem.split_once('-')?.1.parse().ok()
}

fn highest_counter(images: &Path, thread: ThreadId) -> u64 {
    let prefix = format!("{}-", thread.0);
    let Ok(entries) = fs::read_dir(images) else {
        return 0;
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|name| name.starts_with(&prefix))
        .filter_map(|name| counter_of(&name))
        .max()
        .unwrap_or(0)
}

fn unused_counter(highest: u64) -> u64 {
    let mut last = LAST_COUNTER.lock().unwrap_or_else(|e| e.into_inner());
    *last = highest.max(*last) + 1;
    *last
}

fn retire_counter(name: &str) {
    let mut last = LAST_COUNTER.lock().unwrap_or_else(|e| e.into_inner());
    *last = counter_of(name).unwrap_or(0).max(*last);
}

fn store(images: &Path, thread: ThreadId, data: &[u8], ext: &str) -> Result<ImageFile, Refusal> {
    let highest = highest_counter(images, thread);
    loop {
        let counter = unused_counter(highest);
        let name = format!("{}-{counter}.{ext}", thread.0);
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        let opened = state_file::private_file(&mut options).open(images.join(&name));
        match opened {
            Ok(mut file) => {
                let written = file.write_all(data).and_then(|()| file.sync_all());
                if let Err(e) = written {
                    drop(file);
                    let _ = fs::remove_file(images.join(&name));
                    return Err(Refusal::Unreadable(e.to_string()));
                }
                return Ok(ImageFile(name));
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(Refusal::Unreadable(e.to_string())),
        }
    }
}

pub fn copy(folder: &Path, image: &ImageFile, to: ThreadId) -> io::Result<ImageFile> {
    let own = image.0.split_once('-').filter(|_| is_ours(&image.0));
    let (_, rest) = own.ok_or(ErrorKind::InvalidInput)?;
    let copied = ImageFile(format!("{}-{rest}", to.0));
    let images = folder_in(folder);
    state_file::copy_kept(&images.join(&image.0), &images.join(&copied.0))?;
    Ok(copied)
}

pub(super) fn thread_of(image: &ImageFile) -> Option<u64> {
    let name = Some(&image.0).filter(|name| is_ours(name))?;
    name.split_once('-')?.0.parse().ok()
}

pub fn delete(folder: &Path, image: &ImageFile) -> io::Result<()> {
    if !is_ours(&image.0) {
        return Ok(());
    }
    retire_counter(&image.0);
    match fs::remove_file(folder_in(folder).join(&image.0)) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}
