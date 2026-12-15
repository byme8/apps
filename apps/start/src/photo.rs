use std::path::{Path, PathBuf};

use image::{ImageFormat, RgbaImage};

use crate::item::Target;
use crate::webcam_frame::Frame;

const FOLDER: &str = "NoBS Start";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Privacy {
    Camera,
    Microphone,
}

pub fn save(frame: &Frame) -> Result<PathBuf, String> {
    let dir = pictures()
        .ok_or("your Pictures folder was not found")?
        .join(FOLDER);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("Webcam {}.png", stamp()));
    let mut rgba = frame.bgra.clone();
    for px in rgba.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
        px[3] = 255;
    }
    let image = RgbaImage::from_raw(frame.width, frame.height, rgba)
        .ok_or("the frame size does not match its pixels")?;
    image
        .save_with_format(&path, ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    Ok(path)
}

pub fn reveal(path: &Path) {
    let path = path.to_string_lossy();
    #[cfg(target_os = "windows")]
    let target = Target::Program {
        path: "explorer.exe".into(),
        args: format!("/select,\"{path}\""),
    };
    #[cfg(not(target_os = "windows"))]
    let target = Target::Shell {
        line: format!("open -R '{}'", path.replace('\'', "'\\''")),
    };
    crate::launch::run(&target);
}

pub fn open_privacy(which: Privacy) {
    #[cfg(target_os = "windows")]
    let url = match which {
        Privacy::Camera => "ms-settings:privacy-webcam",
        Privacy::Microphone => "ms-settings:privacy-microphone",
    };
    #[cfg(not(target_os = "windows"))]
    let url = match which {
        Privacy::Camera => "x-apple.systempreferences:com.apple.preference.security?Privacy_Camera",
        Privacy::Microphone => {
            "x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone"
        }
    };
    crate::launch::run(&Target::Url { url: url.into() });
}

#[cfg(target_os = "windows")]
fn pictures() -> Option<PathBuf> {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{FOLDERID_Pictures, KF_FLAG_DEFAULT, SHGetKnownFolderPath};
    // SAFETY: FOLDERID_Pictures is a valid static GUID for the duration of the call.
    let raw = unsafe { SHGetKnownFolderPath(&FOLDERID_Pictures, KF_FLAG_DEFAULT, None) }.ok()?;
    // SAFETY: on success `raw` is a NUL-terminated string the shell allocated for this caller.
    let path = unsafe { raw.to_string() }.ok().map(PathBuf::from);
    // SAFETY: `raw` was allocated with CoTaskMemAlloc and is freed once, after the copy above.
    unsafe { CoTaskMemFree(Some(raw.0 as *const _)) };
    path
}

#[cfg(not(target_os = "windows"))]
fn pictures() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").filter(|h| !h.is_empty())?;
    Some(PathBuf::from(home).join("Pictures"))
}

#[repr(C)]
#[derive(Default)]
struct Tm {
    sec: i32,
    min: i32,
    hour: i32,
    mday: i32,
    mon: i32,
    year: i32,
    wday: i32,
    yday: i32,
    isdst: i32,
    #[cfg(not(target_os = "windows"))]
    gmtoff: std::ffi::c_long,
    #[cfg(not(target_os = "windows"))]
    zone: usize,
}

#[cfg(target_os = "windows")]
unsafe extern "C" {
    fn _localtime64_s(tm: *mut Tm, time: *const i64) -> i32;
}

#[cfg(not(target_os = "windows"))]
unsafe extern "C" {
    fn localtime_r(time: *const i64, tm: *mut Tm) -> *mut Tm;
}

fn local_now() -> Option<Tm> {
    let now = crate::commands::now() as i64;
    let mut tm = Tm::default();
    #[cfg(target_os = "windows")]
    // SAFETY: both pointers refer to live locals of the layout the CRT expects.
    let ok = unsafe { _localtime64_s(&mut tm, &now) } == 0;
    #[cfg(not(target_os = "windows"))]
    // SAFETY: both pointers refer to live locals; `Tm` matches the 64-bit libc `struct tm`.
    let ok = !unsafe { localtime_r(&now, &mut tm) }.is_null();
    ok.then_some(tm)
}

fn stamp() -> String {
    match local_now() {
        Some(t) => format!(
            "{:04}-{:02}-{:02} {:02}{:02}{:02}",
            t.year + 1900,
            t.mon + 1,
            t.mday,
            t.hour,
            t.min,
            t.sec
        ),
        None => crate::commands::now().to_string(),
    }
}
