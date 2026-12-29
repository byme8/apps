use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

fn file_name(path: &Path) -> String {
    path.file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
}

fn set_aside_name(path: &Path) -> String {
    format!("{}.bad", file_name(path))
}

fn free_set_aside_path(path: &Path) -> PathBuf {
    let name = set_aside_name(path);
    let mut free = path.with_file_name(&name);
    let mut number = 2;
    while fs::symlink_metadata(&free).is_ok() {
        free = path.with_file_name(format!("{name}-{number}"));
        number += 1;
    }
    free
}

pub fn set_aside(path: &Path) -> io::Result<String> {
    let bad = free_set_aside_path(path);
    match fs::rename(path, &bad) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(file_name(&bad)),
    }
}

pub fn has_set_aside(path: &Path) -> bool {
    let name = set_aside_name(path);
    let Some(Ok(siblings)) = path.parent().map(fs::read_dir) else {
        return true;
    };
    siblings
        .into_iter()
        .any(|sibling| sibling.map_or(true, |s| s.file_name().to_string_lossy().starts_with(&name)))
}

pub fn private_dir(path: &Path) -> io::Result<()> {
    let mut builder = DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.create(path)
}

pub fn private_file(options: &mut OpenOptions) -> &mut OpenOptions {
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(options, 0o600);
    options
}

pub fn copy_kept(from: &Path, to: &Path) -> io::Result<()> {
    fs::hard_link(from, to).or_else(|_| fs::copy(from, to).map(drop))
}

#[cfg(unix)]
pub fn make_private(folder: &Path, name: &str) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    const MODE: u32 = 0o600;
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        if !entry.file_name().to_string_lossy().starts_with(name) {
            continue;
        }
        let about = entry.metadata()?;
        if about.is_file() && about.permissions().mode() & 0o777 != MODE {
            fs::set_permissions(entry.path(), fs::Permissions::from_mode(MODE))?;
        }
    }
    Ok(())
}

#[cfg(not(unix))]
pub fn make_private(_: &Path, _: &str) -> io::Result<()> {
    Ok(())
}

fn write_file(tmp: &Path, text: &str) -> io::Result<()> {
    let mut file: File =
        private_file(OpenOptions::new().write(true).create(true).truncate(true)).open(tmp)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}

pub fn write(path: &Path, text: &str) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        private_dir(dir)?;
    }
    let tmp = path.with_file_name(format!("{}.{}.tmp", file_name(path), std::process::id()));
    let written = write_file(&tmp, text).and_then(|()| fs::rename(&tmp, path));
    if written.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    written
}
