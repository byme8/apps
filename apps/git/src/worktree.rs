use std::fs::{self, OpenOptions};
use std::io;
use std::path::Path;

pub fn join(dir: &str, name: &str) -> Result<String, String> {
    let name = name.trim().replace('\\', "/");
    if name.is_empty() {
        return Err("Enter a name.".into());
    }
    if name.starts_with('/') || Path::new(&name).is_absolute() {
        return Err("Enter a name inside the repository, not an absolute path.".into());
    }
    let parts: Vec<&str> = name.split('/').collect();
    if parts
        .iter()
        .any(|p| p.is_empty() || *p == "." || *p == "..")
    {
        return Err("A name cannot have empty parts, \".\" or \"..\".".into());
    }
    if let Some(c) = name
        .chars()
        .find(|c| ":*?\"<>|".contains(*c) || c.is_control())
    {
        return Err(format!("A name cannot contain {c:?}."));
    }
    if parts.iter().any(|p| p.eq_ignore_ascii_case(".git")) {
        return Err("A name cannot go inside .git.".into());
    }
    let dir = dir.trim_end_matches('/');
    Ok(if dir.is_empty() {
        name
    } else {
        format!("{dir}/{name}")
    })
}

pub fn create(root: &Path, rel: &str, folder: bool) -> io::Result<()> {
    let path = root.join(rel);
    if fs::symlink_metadata(&path).is_ok() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("{rel} already exists"),
        ));
    }
    if folder {
        return fs::create_dir_all(&path);
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map(|_| ())
}

pub const TRASH: &str = if cfg!(windows) {
    "Recycle Bin"
} else {
    "Trash"
};

fn outside(rel: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        format!("{rel:?} is not a path inside the repository"),
    )
}

pub fn remove(root: &Path, rel: &str, permanent: bool) -> io::Result<()> {
    let inside = !rel.is_empty()
        && rel
            .split(['/', '\\'])
            .all(|p| !p.is_empty() && p != "." && p != ".." && !p.eq_ignore_ascii_case(".git"));
    if !inside || Path::new(rel).is_absolute() {
        return Err(outside(rel));
    }
    let path = root.join(rel);
    let parent = path.parent().ok_or_else(|| outside(rel))?.canonicalize()?;
    if !parent.starts_with(root.canonicalize()?) {
        return Err(outside(rel));
    }
    if !permanent {
        return trash::delete(&path).map_err(io::Error::other);
    }
    if fs::symlink_metadata(&path)?.is_dir() {
        return fs::remove_dir_all(&path);
    }
    fs::remove_file(&path).or_else(|e| {
        if cfg!(windows) {
            fs::remove_dir(&path)
        } else {
            Err(e)
        }
    })
}
