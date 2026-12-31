use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process;

use super::plan::Planned;

pub struct Written {
    pub count: usize,
    pub failure: Option<String>,
}

#[derive(Default)]
struct Leftovers {
    files: Vec<PathBuf>,
    folders: Vec<PathBuf>,
}

impl Drop for Leftovers {
    fn drop(&mut self) {
        for file in &self.files {
            let _ = fs::remove_file(file);
        }
        for folder in self.folders.iter().rev() {
            let _ = fs::remove_dir(folder);
        }
    }
}

pub fn write(files: &[Planned]) -> Result<Written, String> {
    for file in files {
        unchanged(file).map_err(|reason| format!("Nothing was written. {} {reason}", file.path))?;
    }
    let mut leftovers = Leftovers::default();
    let mut staged = Vec::new();
    for (at, file) in files.iter().enumerate() {
        let temp = stage(file, at, &mut leftovers).map_err(|error| {
            format!(
                "Nothing was written. {} cannot be written: {error}",
                file.path
            )
        })?;
        staged.push(temp);
    }
    for (count, (file, temp)) in files.iter().zip(&staged).enumerate() {
        if let Err(error) = settle(file, temp) {
            let failure = format!("{} could not be written: {error}.", file.path);
            if count == 0 {
                return Err(format!("Nothing was written. {failure}"));
            }
            return Ok(Written {
                count,
                failure: Some(failure),
            });
        }
    }
    Ok(Written {
        count: files.len(),
        failure: None,
    })
}

fn unchanged(file: &Planned) -> Result<(), String> {
    let Some(old) = &file.old else {
        return match fs::symlink_metadata(&file.full) {
            Ok(_) => Err("exists already.".into()),
            Err(_) => Ok(()),
        };
    };
    let now = fs::read(&file.full).map_err(|error| format!("cannot be read: {error}"))?;
    if now != old.as_bytes() {
        return Err("was changed by another program at this moment. Try again.".into());
    }
    OpenOptions::new()
        .write(true)
        .open(&file.full)
        .map(drop)
        .map_err(|error| format!("cannot be written: {error}"))
}

fn stage(file: &Planned, at: usize, leftovers: &mut Leftovers) -> io::Result<PathBuf> {
    let folder = file.full.parent().ok_or(ErrorKind::NotFound)?;
    make(folder, leftovers)?;
    let name = file.full.file_name().ok_or(ErrorKind::NotFound)?;
    let name = format!(".{}.{}-{at}.tmp", name.to_string_lossy(), process::id());
    let temp = folder.join(name);
    let mut opened = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)?;
    leftovers.files.push(temp.clone());
    opened.write_all(file.new.as_bytes())?;
    if file.old.is_some() {
        opened.set_permissions(fs::metadata(&file.full)?.permissions())?;
    }
    opened.sync_all()?;
    Ok(temp)
}

fn make(folder: &Path, leftovers: &mut Leftovers) -> io::Result<()> {
    if folder.is_dir() {
        return Ok(());
    }
    if let Some(parent) = folder.parent() {
        make(parent, leftovers)?;
    }
    fs::create_dir(folder)?;
    leftovers.folders.push(folder.to_path_buf());
    Ok(())
}

fn settle(file: &Planned, temp: &Path) -> io::Result<()> {
    if file.old.is_some() {
        return fs::rename(temp, &file.full);
    }
    match fs::hard_link(temp, &file.full) {
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Err(error),
        Err(_) if fs::symlink_metadata(&file.full).is_err() => fs::rename(temp, &file.full),
        done => done,
    }
}
