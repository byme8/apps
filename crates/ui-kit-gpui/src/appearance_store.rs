use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, SystemTime};

use gpui::{App, Task};

use crate::theme::{self, Appearance};

const POLL: Duration = Duration::from_secs(1);
pub const OVERRIDE_VAR: &str = "NOBS_APPEARANCE";

pub fn default_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        let appdata = std::env::var_os("APPDATA")?;
        Some(Path::new(&appdata).join("NoBS").join("appearance.txt"))
    }
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var_os("HOME")?;
        Some(
            Path::new(&home)
                .join("Library")
                .join("Application Support")
                .join("NoBS")
                .join("appearance.txt"),
        )
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".config")))?;
        Some(base.join("NoBS").join("appearance.txt"))
    }
}

pub fn parse(text: &str) -> Appearance {
    match text.trim().to_ascii_lowercase().as_str() {
        "light" => Appearance::Light,
        "dark" => Appearance::Dark,
        _ => Appearance::System,
    }
}

pub fn parse_override(value: Option<&str>) -> Option<Appearance> {
    match value?.trim().to_ascii_lowercase().as_str() {
        "light" => Some(Appearance::Light),
        "dark" => Some(Appearance::Dark),
        "system" => Some(Appearance::System),
        _ => None,
    }
}

pub fn capture_override() -> Option<Appearance> {
    parse_override(std::env::var(OVERRIDE_VAR).ok().as_deref())
}

pub fn follow_saved(cx: &mut App) {
    if let Some(appearance) = capture_override() {
        apply(appearance, cx);
    } else if let Some(path) = default_path() {
        apply_saved(&path, cx);
        watch(path, cx).detach();
    }
}

pub fn word(appearance: Appearance) -> &'static str {
    match appearance {
        Appearance::System => "system",
        Appearance::Light => "light",
        Appearance::Dark => "dark",
    }
}

pub fn load(path: &Path) -> io::Result<Appearance> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(parse(&text)),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Appearance::System),
        Err(err) => Err(err),
    }
}

fn temp_path(path: &Path) -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(format!(".{}.{n}.tmp", std::process::id()));
    PathBuf::from(tmp)
}

pub fn save(path: &Path, appearance: Appearance) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = temp_path(path);
    let written = fs::write(&tmp, word(appearance)).and_then(|()| fs::rename(&tmp, path));
    if written.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    written
}

pub fn apply(appearance: Appearance, cx: &mut App) {
    theme::set_appearance(appearance, cx);
}

pub fn apply_saved(path: &Path, cx: &mut App) -> Appearance {
    if let Ok(appearance) = load(path) {
        apply(appearance, cx);
    }
    theme::appearance()
}

fn stamp(path: &Path) -> io::Result<Option<(SystemTime, u64)>> {
    match fs::metadata(path) {
        Ok(meta) => Ok(Some((meta.modified()?, meta.len()))),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err),
    }
}

pub fn watch(path: PathBuf, cx: &mut App) -> Task<()> {
    let mut seen = stamp(&path).ok().flatten();
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(POLL).await;
            let Ok(now) = stamp(&path) else {
                continue;
            };
            if now == seen {
                continue;
            }
            let Ok(appearance) = load(&path) else {
                continue;
            };
            seen = now;
            if appearance != theme::appearance() {
                cx.update(|cx| apply(appearance, cx));
            }
        }
    })
}
