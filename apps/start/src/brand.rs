use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};

use gpui::{Image, ImageFormat};

pub const MARK: &str = "mark.svg";

const FILES: [(&str, &[u8]); 10] = [
    ("mark.svg", include_bytes!("../../../brand/icons/mark.svg")),
    (
        "clean.svg",
        include_bytes!("../../../brand/icons/clean.svg"),
    ),
    (
        "tasks.svg",
        include_bytes!("../../../brand/icons/tasks.svg"),
    ),
    (
        "audio.svg",
        include_bytes!("../../../brand/icons/audio.svg"),
    ),
    (
        "files.svg",
        include_bytes!("../../../brand/icons/files.svg"),
    ),
    (
        "desktop.svg",
        include_bytes!("../../../brand/icons/desktop.svg"),
    ),
    (
        "start.svg",
        include_bytes!("../../../brand/icons/start.svg"),
    ),
    ("git.svg", include_bytes!("../../../brand/icons/git.svg")),
    (
        "whisper.svg",
        include_bytes!("../../../brand/icons/whisper.svg"),
    ),
    (
        "harness.svg",
        include_bytes!("../../../brand/icons/harness.svg"),
    ),
];

pub fn image(file: &str) -> Option<Arc<Image>> {
    static CACHE: OnceLock<Mutex<HashMap<&'static str, Arc<Image>>>> = OnceLock::new();
    let (name, bytes) = FILES.iter().find(|(n, _)| *n == file)?;
    let mut cache = CACHE.get_or_init(Default::default).lock().ok()?;
    Some(
        cache
            .entry(name)
            .or_insert_with(|| Arc::new(Image::from_bytes(ImageFormat::Svg, bytes.to_vec())))
            .clone(),
    )
}

pub fn app_icon(dir: &str) -> &'static str {
    static CACHE: OnceLock<Mutex<HashMap<String, &'static str>>> = OnceLock::new();
    let Ok(mut cache) = CACHE.get_or_init(Default::default).lock() else {
        return MARK;
    };
    cache
        .entry(dir.to_owned())
        .or_insert_with(|| embedded_name(dir))
}

fn embedded_name(dir: &str) -> &'static str {
    let Ok(text) = std::fs::read_to_string(Path::new(dir).join("build.rs")) else {
        return MARK;
    };
    let Some(start) = text.find("embed(\"") else {
        return MARK;
    };
    let rest = &text[start + 7..];
    let path = rest.split('"').next().unwrap_or("");
    let file = path.rsplit(['/', '\\']).next().unwrap_or("");
    FILES
        .iter()
        .find(|(n, _)| *n == file)
        .map_or(MARK, |(n, _)| n)
}
