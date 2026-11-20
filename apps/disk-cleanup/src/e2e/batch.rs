use std::path::{Path, PathBuf};

use super::fake_ops::FakeOps;
use super::fixture::in_fixture;
use super::harness::App;
use super::{KB, MB};

pub(super) const BATCH: [(&str, u64); 3] = [
    ("cache.bin", 3 * MB),
    ("archive.zip", 500 * KB),
    ("notes.txt", 2 * KB),
];

pub(super) fn size_of(path: &Path) -> u64 {
    let name = path.file_name().unwrap();
    BATCH.iter().find(|(n, _)| name == *n).unwrap().1
}

pub(super) fn batch_total() -> u64 {
    BATCH.iter().map(|(_, size)| size).sum()
}

pub(super) fn mark_batch_and_confirm(app: &mut App) {
    app.press("down down space down down space down space");
    assert_eq!(app.marked(), ["cache.bin", "archive.zip", "notes.txt"]);

    app.click_button("marked delete");
    assert_eq!(app.dialog(), Some((3, false)));
    app.click_button("confirm go");
    assert_eq!(app.dialog(), None);
}

pub(super) fn assert_batch_sent_to_the_bin(ops: &FakeOps) {
    let expected: Vec<(PathBuf, bool)> =
        BATCH.iter().map(|(n, _)| (in_fixture(n), false)).collect();
    assert_eq!(ops.deleted(), expected);
}
