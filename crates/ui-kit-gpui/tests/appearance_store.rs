use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use ui_kit_gpui::appearance_store::{load, parse, parse_override, save, word};
use ui_kit_gpui::theme::Appearance;

const ALL: [Appearance; 3] = [Appearance::System, Appearance::Light, Appearance::Dark];

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> TempDir {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "ui-kit-appearance-store-{}-{n}",
            std::process::id()
        ));
        fs::create_dir(&dir).expect("create the test's own temp dir");
        TempDir(dir)
    }

    fn file(&self) -> PathBuf {
        self.0.join("appearance.txt")
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn tmp_files(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".tmp"))
        .collect()
}

#[test]
fn parse_accepts_any_case_and_whitespace_and_falls_back_to_system() {
    // TEST_POINT: the file is hand-editable, so " Light\r\n" must mean light, and anything
    // unrecognised must mean "follow the system" rather than an error or a stale mode.
    for a in ALL {
        assert_eq!(parse(word(a)), a, "round trip of {a:?}");
    }
    assert_eq!(parse("  LIGHT\r\n"), Appearance::Light);
    assert_eq!(parse("\tDark "), Appearance::Dark);
    assert_eq!(parse("System"), Appearance::System);
    for garbage in ["", "   ", "dim", "light dark", "\u{feff}light"] {
        assert_eq!(parse(garbage), Appearance::System, "garbage {garbage:?}");
    }
}

#[test]
fn override_takes_only_the_three_words_and_ignores_anything_else() {
    // TEST_POINT: a capture run forces a mode only with light, dark or system; an unset or
    // unrecognised NOBS_APPEARANCE must leave the app on the saved file, never force System.
    assert_eq!(parse_override(None), None);
    assert_eq!(parse_override(Some(" LIGHT\r\n")), Some(Appearance::Light));
    assert_eq!(parse_override(Some("Dark")), Some(Appearance::Dark));
    assert_eq!(parse_override(Some("\tsystem ")), Some(Appearance::System));
    for ignored in ["", "  ", "1", "dim", "light dark"] {
        assert_eq!(parse_override(Some(ignored)), None, "value {ignored:?}");
    }
}

#[test]
fn save_then_load_returns_each_value_and_leaves_no_temp_file() {
    // TEST_POINT: every app in the suite reads what another saved; a write must round-trip and the
    // atomic rename must not leave its temp file behind next to the setting.
    let dir = TempDir::new();
    let path = dir.file();
    for a in ALL {
        save(&path, a).expect("save");
        assert_eq!(load(&path).expect("load"), a, "load after save of {a:?}");
        assert!(
            tmp_files(&dir.0).is_empty(),
            "tmp files after saving {a:?}: {:?}",
            tmp_files(&dir.0)
        );
    }
}

#[test]
fn missing_file_loads_as_system_unreadable_path_is_an_error() {
    // TEST_POINT: a first run has no file and must follow the system; a path that exists but
    // cannot be read must surface as an error so the caller keeps the current mode.
    let dir = TempDir::new();
    let path = dir.file();
    assert_eq!(load(&path).expect("missing file"), Appearance::System);
    fs::create_dir(&path).unwrap();
    assert!(
        load(&path).is_err(),
        "a directory at the path must not load as a value"
    );
}

#[test]
fn concurrent_saves_both_succeed_and_leave_one_value() {
    // TEST_POINT: two apps can switch the suite setting at the same moment; both writes must
    // succeed, the file must hold one of the two words whole, and no temp file may remain.
    for round in 0..50 {
        let dir = TempDir::new();
        let path = dir.file();
        let results = std::thread::scope(|s| {
            let a = s.spawn(|| save(&path, Appearance::Light));
            let b = s.spawn(|| save(&path, Appearance::Dark));
            [a.join().unwrap(), b.join().unwrap()]
        });
        for (who, r) in ["light", "dark"].iter().zip(&results) {
            assert!(r.is_ok(), "round {round}: {who} save failed: {r:?}");
        }
        let text = fs::read_to_string(&path).unwrap();
        assert!(
            text == "light" || text == "dark",
            "round {round}: file holds {text:?}"
        );
        assert!(
            tmp_files(&dir.0).is_empty(),
            "round {round}: tmp files {:?}",
            tmp_files(&dir.0)
        );
    }
}
