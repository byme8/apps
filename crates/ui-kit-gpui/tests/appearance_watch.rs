mod common;

use std::fs;
use std::time::Duration;

use common::app_theme;
use gpui::TestAppContext;
use ui_kit_gpui::appearance_store::{save, watch};
use ui_kit_gpui::theme::{self, Appearance};

struct TempDir(std::path::PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[gpui::test]
fn watch_applies_a_changed_file_and_ignores_an_unreadable_one(cx: &mut TestAppContext) {
    // TEST_POINT: switching the mode in one app reaches the others through the shared file within
    // a poll tick, and a file that turns unreadable must not flip the running app to some default.
    let dir = TempDir(
        std::env::temp_dir().join(format!("ui-kit-appearance-watch-{}", std::process::id())),
    );
    fs::create_dir(&dir.0).expect("create the test's own temp dir");
    let path = dir.0.join("appearance.txt");
    save(&path, Appearance::Dark).unwrap();
    let _watch = cx.update(|cx| {
        theme::install(cx, app_theme::theme());
        theme::set_appearance(Appearance::Dark, cx);
        watch(path.clone(), cx)
    });

    save(&path, Appearance::Light).unwrap();
    cx.executor().advance_clock(Duration::from_millis(1100));
    cx.run_until_parked();
    assert_eq!(
        theme::appearance(),
        Appearance::Light,
        "after the file changed to light"
    );

    fs::remove_file(&path).unwrap();
    fs::create_dir(&path).unwrap();
    cx.executor().advance_clock(Duration::from_millis(1100));
    cx.run_until_parked();
    assert_eq!(
        theme::appearance(),
        Appearance::Light,
        "after the file became unreadable"
    );
}
