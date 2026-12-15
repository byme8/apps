//! Helpers that touch the outside world: formatting, drives, opening files and deleting.

use std::path::{Path, PathBuf};
use std::process::Command;

pub fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut v = bytes as f64;
    let mut unit = 0;
    while v >= 1024.0 && unit < UNITS.len() - 1 {
        v /= 1024.0;
        unit += 1;
    }
    if v >= 100.0 {
        format!("{v:.0} {}", UNITS[unit])
    } else if v >= 10.0 {
        format!("{v:.1} {}", UNITS[unit])
    } else {
        format!("{v:.2} {}", UNITS[unit])
    }
}

pub fn format_count(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

pub trait FileOps: Send + Sync {
    fn delete(&self, path: &Path, permanent: bool) -> Result<(), String>;
    fn open(&self, path: &Path);
    fn reveal(&self, path: &Path);
}

pub struct SystemOps;

impl FileOps for SystemOps {
    fn delete(&self, path: &Path, permanent: bool) -> Result<(), String> {
        delete(path, permanent)
    }

    fn open(&self, path: &Path) {
        open(path);
    }

    fn reveal(&self, path: &Path) {
        reveal(path);
    }
}

pub struct DriveInfo {
    pub mount: PathBuf,
    pub label: String,
    pub total: u64,
    pub available: u64,
}

pub fn list_drives() -> Vec<DriveInfo> {
    let disks = sysinfo::Disks::new_with_refreshed_list();
    let mut drives: Vec<DriveInfo> = disks
        .list()
        .iter()
        .filter(|d| {
            #[cfg(target_os = "macos")]
            {
                let mount = d.mount_point().to_string_lossy();
                !mount.starts_with("/System/Volumes/")
            }
            #[cfg(not(target_os = "macos"))]
            {
                let _ = d;
                true
            }
        })
        .map(|d| DriveInfo {
            mount: d.mount_point().to_path_buf(),
            label: d.name().to_string_lossy().into_owned(),
            total: d.total_space(),
            available: d.available_space(),
        })
        .collect();
    drives.sort_by(|a, b| a.mount.cmp(&b.mount));
    drives.dedup_by(|a, b| a.mount == b.mount);
    drives
}

/// Open a file or folder with the default application.
pub fn open(path: &Path) {
    #[cfg(target_os = "windows")]
    let _ = Command::new("explorer").arg(path).spawn();
    #[cfg(target_os = "macos")]
    let _ = Command::new("open").arg(path).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = Command::new("xdg-open").arg(path).spawn();
}

/// Show the item selected in the system file manager.
pub fn reveal(path: &Path) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let _ = Command::new("explorer")
            .raw_arg(format!("/select,\"{}\"", path.display()))
            .spawn();
    }
    #[cfg(target_os = "macos")]
    let _ = Command::new("open").arg("-R").arg(path).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = Command::new("xdg-open")
        .arg(path.parent().unwrap_or(path))
        .spawn();
}

/// Delete a path, either into the Recycle Bin / Trash or permanently.
pub fn delete(path: &Path, permanent: bool) -> Result<(), String> {
    if permanent {
        let md = std::fs::symlink_metadata(path).map_err(|e| e.to_string())?;
        if md.is_dir() {
            std::fs::remove_dir_all(path)
        } else {
            std::fs::remove_file(path)
        }
        .map_err(|e| e.to_string())
    } else {
        trash::delete(path).map_err(|e| e.to_string())
    }
}

/// Paths that are almost certainly a bad idea to delete.
pub fn is_risky(path: &Path) -> bool {
    if path.parent().is_none() {
        return true; // drive root
    }
    let raw = path.to_string_lossy().to_lowercase();
    if raw.starts_with('/') {
        let trimmed = raw.trim_end_matches('/');
        const UNIX_RISKY: [&str; 12] = [
            "/system",
            "/library",
            "/applications",
            "/usr",
            "/bin",
            "/sbin",
            "/etc",
            "/var",
            "/private",
            "/dev",
            "/cores",
            "/users",
        ];
        if UNIX_RISKY.contains(&trimmed) || trimmed.starts_with("/system/") {
            return true;
        }
        let parts: Vec<&str> = trimmed.split('/').collect();
        return parts.len() == 3 && parts[1] == "users";
    }
    let lower = raw.replace('/', "\\");
    let lower = lower.trim_end_matches('\\');
    if lower.len() == 2 && lower.ends_with(':') {
        return true; // Windows drive root parsed on non-Windows host
    }
    const RISKY: [&str; 9] = [
        ":\\windows",
        ":\\program files",
        ":\\program files (x86)",
        ":\\programdata",
        ":\\users",
        ":\\system volume information",
        ":\\recovery",
        ":\\boot",
        ":\\$recycle.bin",
    ];
    if RISKY.iter().any(|r| lower.len() > 1 && &lower[1..] == *r) {
        return true;
    }
    if lower.contains(":\\windows\\") {
        return true;
    }
    // A user's profile folder itself (C:\Users\name)
    let parts: Vec<&str> = lower.split('\\').collect();
    parts.len() == 3 && parts[1] == "users"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(1536), "1.50 KB");
        assert_eq!(format_size(50 * 1024 * 1024), "50.0 MB");
        assert_eq!(format_size(300 * 1024 * 1024 * 1024), "300 GB");
        assert_eq!(format_count(1234567), "1,234,567");
    }

    #[test]
    fn risky_paths() {
        assert!(is_risky(Path::new("C:\\")));
        assert!(is_risky(Path::new("C:\\Windows")));
        assert!(is_risky(Path::new("C:\\Windows\\System32")));
        assert!(is_risky(Path::new("C:\\Users\\bob")));
        assert!(!is_risky(Path::new("C:\\Users\\bob\\Downloads")));
        assert!(!is_risky(Path::new("D:\\games\\old")));
    }
}
