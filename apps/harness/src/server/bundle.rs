use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::path::{Path, PathBuf};

use ui_kit_gpui::app_dirs;

const BUNDLE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/server.mjs"));

pub fn unpack() -> io::Result<PathBuf> {
    let dir = app_dirs::app("harness")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "the home folder is not known"))?
        .join("server");
    fs::create_dir_all(&dir)?;
    let mut hasher = DefaultHasher::new();
    BUNDLE.hash(&mut hasher);
    let name = format!("{:016x}", hasher.finish());
    let file = dir.join(format!("{name}.mjs"));
    if fs::read(&file).is_ok_and(|found| found == BUNDLE) {
        return Ok(file);
    }
    let fresh = dir.join(format!("{name}.{}.tmp", std::process::id()));
    fs::write(&fresh, BUNDLE)?;
    fs::rename(&fresh, &file)?;
    remove_older(&dir, &file);
    Ok(file)
}

fn remove_older(dir: &Path, current: &Path) {
    let files = fs::read_dir(dir).into_iter().flatten().flatten();
    for file in files.map(|entry| entry.path()) {
        if file != current && file.extension().is_some_and(|kind| kind == "mjs") {
            let _ = fs::remove_file(file);
        }
    }
}
