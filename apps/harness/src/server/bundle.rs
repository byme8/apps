use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::path::{Path, PathBuf};

const BUNDLE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/server.mjs"));

const FOLDER: &str = "server";

pub fn unpack(data: &Path) -> io::Result<PathBuf> {
    let dir = data.join(FOLDER);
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

#[cfg(test)]
mod tests {
    use super::{FOLDER, unpack};
    use crate::store::tests::support::Scratch;

    #[test]
    fn the_server_is_unpacked_into_the_data_folder_and_older_ones_leave_only_there() {
        // TEST_POINT: a trial with a data folder of its own must not touch the one of the user
        let (one, other) = (Scratch::new(), Scratch::new());
        let first = unpack(one.path()).expect("the server");
        assert_eq!(first.parent(), Some(one.file(FOLDER).as_path()));
        let old = one.file(FOLDER).join("old.mjs");
        std::fs::write(&old, "old").expect("an older server");
        std::fs::remove_file(&first).expect("as if it is another build");

        unpack(other.path()).expect("the server");
        assert!(old.exists());
        assert_eq!(unpack(one.path()).expect("the server"), first);
        assert!(first.exists() && !old.exists());
    }
}
