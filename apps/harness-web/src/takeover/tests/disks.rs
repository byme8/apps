use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::{COPY, bytes, mark, names};
use crate::process;
use crate::store::tests::published::last;
use crate::store::tests::support::Scratch;
use crate::takeover::{MARK, Refusal, keep, system};

const LARGE: usize = 8_000_000;

struct Disk {
    at: PathBuf,
    _image: Scratch,
}

fn hdiutil(args: &[&str]) {
    let output = process::program(Path::new("/usr/bin/hdiutil"))
        .args(args)
        .output()
        .expect("hdiutil");
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{args:?}: {said}");
}

impl Disk {
    fn new(system: &str, size: &str) -> Self {
        let image = Scratch::new();
        let (file, at) = (image.file("disk.dmg"), image.file("disk"));
        fs::create_dir(&at).expect("a place for the disk");
        let name = image.path().file_name().expect("a name").to_string_lossy();
        let (file, place) = (file.to_string_lossy(), at.to_string_lossy());
        hdiutil(&[
            "create", "-size", size, "-fs", system, "-volname", &name, &file,
        ]);
        hdiutil(&["attach", &file, "-nobrowse", "-mountpoint", &place]);
        Self { at, _image: image }
    }

    fn filled(&self) -> PathBuf {
        let data = self.at.join("harness");
        fs::create_dir(&data).expect("a data folder");
        last::write(&data);
        let mut noise = vec![0; LARGE];
        getrandom::fill(&mut noise).expect("random bytes");
        fs::write(data.join("images/3-3.png"), noise).expect("a large picture");
        data
    }

    fn copies(&self) -> Vec<String> {
        let mut names = names(&self.at);
        names.retain(|name| name.starts_with("harness"));
        names
    }
}

impl Drop for Disk {
    fn drop(&mut self) {
        let _ = process::program(Path::new("/usr/bin/hdiutil"))
            .args(["detach", "-force"])
            .arg(&self.at)
            .output();
    }
}

fn plenty(_: &Path) -> io::Result<Option<u64>> {
    Ok(Some(u64::MAX))
}

fn unknown(_: &Path) -> io::Result<Option<u64>> {
    Ok(None)
}

#[test]
fn too_little_room_is_told_before_a_byte_is_written() {
    // TEST_POINT: R22, the free space is looked at first, also where a copy would need none
    for kind in ["HFS+", "APFS"] {
        let disk = Disk::new(kind, "16m");
        let data = disk.filled();
        let before = bytes(&data);

        let refusal = keep(&data, system::free).expect_err("no start");

        assert!(matches!(&refusal, Refusal::NoRoom { .. }), "{refusal:?}");
        let text = refusal.text();
        assert!(
            text.contains(" MB are free. Nothing was changed. Free some"),
            "{text}"
        );
        assert_eq!(disk.copies(), ["harness"], "{kind}");
        assert_eq!(bytes(&data), before, "{kind}");
    }
}

#[test]
fn a_disk_that_fills_in_the_copy_leaves_the_folder_and_no_part_of_a_copy() {
    // TEST_POINT: R22, a full disk does not start Harness on the old folder and changes nothing
    let disk = Disk::new("HFS+", "16m");
    let data = disk.filled();
    let before = bytes(&data);

    let refusal = keep(&data, plenty).expect_err("no start");

    assert!(matches!(&refusal, Refusal::Full), "{refusal:?}");
    assert_eq!(disk.copies(), ["harness"]);
    assert_eq!(bytes(&data), before);
    assert!(!data.join(MARK).exists());

    fs::remove_file(data.join("images/3-3.png")).expect("room");
    keep(&data, unknown).expect("a start once there is room");
    assert_eq!(disk.copies(), ["harness", COPY]);
    assert!(mark(&data).contains(COPY));
}
