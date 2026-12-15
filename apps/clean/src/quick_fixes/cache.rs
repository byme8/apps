use std::fs::{self, Metadata};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use super::{Finding, Target};

pub(super) fn inspect(home: &Path, paths: &[&str]) -> Finding {
    let paths: Vec<_> = paths.iter().map(PathBuf::from).collect();
    let result = paths.iter().try_fold(0_u64, |total, path| {
        let path = checked_path(home, path)?;
        Ok::<_, io::Error>(total.saturating_add(size(&path)?))
    });
    match result {
        Ok(bytes) => Finding::measured(
            crate::ops::format_size(bytes),
            (bytes > 0).then(|| Target::Cache {
                home: home.to_owned(),
                paths,
            }),
        ),
        Err(error) => Finding::unavailable(error.to_string()),
    }
}

fn linked(metadata: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        metadata.file_attributes() & 0x400 != 0 // FILE_ATTRIBUTE_REPARSE_POINT
    }
    #[cfg(not(windows))]
    metadata.is_symlink()
}

fn same_device(parent: &Metadata, child: &Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        parent.dev() == child.dev()
    }
    #[cfg(not(unix))]
    {
        let _ = (parent, child);
        true
    }
}

fn checked_path(home: &Path, relative: &Path) -> io::Result<PathBuf> {
    let root = fs::symlink_metadata(home)?;
    if linked(&root) || !root.is_dir() {
        return Err(io::Error::other(
            "The home folder is no longer a regular directory.",
        ));
    }
    let mut path = home.to_owned();
    for component in relative.components() {
        let std::path::Component::Normal(name) = component else {
            return Err(io::Error::other("Invalid cache path."));
        };
        path.push(name);
        let Some(entry) = metadata(&path)? else {
            return Ok(home.join(relative));
        };
        if linked(&entry) || !entry.is_dir() || !same_device(&root, &entry) {
            return Err(io::Error::other(format!(
                "Skipped redirected cache path {}",
                path.display()
            )));
        }
    }
    Ok(path)
}

fn metadata(path: &Path) -> io::Result<Option<Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(entry) => Ok(Some(entry)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

pub(super) fn size(path: &Path) -> io::Result<u64> {
    let Some(root) = metadata(path)? else {
        return Ok(0);
    };
    walk(path, &root, false)
}

fn walk(path: &Path, root: &Metadata, remove: bool) -> io::Result<u64> {
    let Some(entry) = metadata(path)? else {
        return Ok(0);
    };
    if linked(&entry) || !same_device(root, &entry) {
        if remove && entry.is_symlink() {
            // A link inside a cache is safe to unlink without traversing it.
            #[cfg(windows)]
            {
                use std::os::windows::fs::FileTypeExt;
                if entry.file_type().is_symlink_dir() {
                    fs::remove_dir(path)?;
                    return Ok(0);
                }
            }
            fs::remove_file(path)?;
        }
        return Ok(0);
    }
    if entry.is_dir() {
        let mut bytes = 0_u64;
        for child in fs::read_dir(path)? {
            bytes = bytes.saturating_add(walk(&child?.path(), root, remove)?);
        }
        if remove {
            fs::remove_dir(path)?;
        }
        Ok(bytes)
    } else {
        if remove {
            fs::remove_file(path)?;
        }
        Ok(entry.len())
    }
}

pub(super) fn clean(home: &Path, paths: &[PathBuf]) -> Result<(), String> {
    let root = fs::symlink_metadata(home).map_err(|error| error.to_string())?;
    for relative in paths {
        let path = checked_path(home, relative).map_err(|error| error.to_string())?;
        let Some(_) = metadata(&path).map_err(|error| error.to_string())? else {
            continue;
        };
        // Keep the cache directory itself so tools retain its permissions.
        for child in fs::read_dir(&path).map_err(|error| error.to_string())? {
            let child = child.map_err(|error| error.to_string())?.path();
            walk(&child, &root, true).map_err(|error| format!("{}: {error}", child.display()))?;
        }
    }
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn cleanup_leaves_data_behind_symlinks_alone() {
        let root = std::env::temp_dir().join(format!("aclean-quick-fixes-{}", std::process::id()));
        let home = root.join("home");
        let outside = root.join("outside");
        let cache = home.join(".npm/_cacache");
        fs::create_dir_all(&cache).unwrap();
        fs::create_dir_all(&outside).unwrap();
        fs::write(cache.join("package"), b"cached bytes").unwrap();
        fs::write(outside.join("keep"), b"project data").unwrap();
        symlink(&outside, cache.join("link")).unwrap();
        symlink(&outside, home.join(".cargo")).unwrap();

        let home = home.canonicalize().unwrap();
        let cache_path = PathBuf::from(".npm/_cacache");
        let redirected_path = PathBuf::from(".cargo/registry/cache");
        let reported_size = size(&cache).unwrap();
        let rejected = clean(&home, &[redirected_path]).is_err();
        let cleaned = clean(&home, &[cache_path]).is_ok();
        let outside_untouched = fs::read(outside.join("keep")).unwrap();
        let cache_is_empty = fs::read_dir(&cache).unwrap().next().is_none();
        fs::remove_dir_all(root).unwrap();

        assert_eq!(reported_size, b"cached bytes".len() as u64);
        assert!(rejected);
        assert!(cleaned && cache_is_empty);
        assert_eq!(outside_untouched, b"project data");
    }
}
