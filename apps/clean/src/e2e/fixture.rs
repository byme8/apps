use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::{KB, LOG_FILES, MB};
use crate::scanner::ScanNode;
use crate::tree::Tree;

fn file(name: &str, size: u64) -> ScanNode {
    ScanNode {
        name: name.into(),
        is_dir: false,
        size,
        files: 1,
        dirs: 0,
        modified: None,
        error: false,
        children: vec![],
    }
}

fn dir(name: &str, children: Vec<ScanNode>) -> ScanNode {
    let mut node = ScanNode {
        is_dir: true,
        children,
        ..file(name, 0)
    };
    node.recompute_totals();
    node
}

fn aged(mut node: ScanNode, day: u64) -> ScanNode {
    node.modified = Some(SystemTime::UNIX_EPOCH + Duration::from_secs(day * 86_400));
    node
}

pub(super) fn fixture() -> Tree {
    let logs = (0..LOG_FILES)
        .map(|i| file(&format!("log-{i:02}.txt"), (LOG_FILES - i) as u64 * KB))
        .collect();
    let media = vec![
        file("video.mp4", 4 * MB),
        dir("raw", vec![file("clip.mov", 2 * MB)]),
        file("photo.jpg", MB),
    ];
    let root = dir(
        "Fixture",
        vec![
            aged(dir("media", media), 2),
            aged(file("cache.bin", 3 * MB), 1),
            aged(dir("logs", logs), 4),
            aged(file("archive.zip", 500 * KB), 3),
            aged(file("notes.txt", 2 * KB), 5),
        ],
    );
    Tree::from_scan(PathBuf::from("Fixture"), root)
}

pub(super) fn in_fixture(name: &str) -> PathBuf {
    Path::new("Fixture").join(name)
}
