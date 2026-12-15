use super::*;

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("nobs_start_test_{name}_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn app(root: &Path, folder: &str, package: &str, exe: bool) {
    let dir = root.join(APPS_DIR).join(folder);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("Cargo.toml"),
        format!("[package]\nname = \"{package}\"\n"),
    )
    .unwrap();
    if exe {
        let debug = root.join("target").join("debug");
        std::fs::create_dir_all(&debug).unwrap();
        let bin = format!("{package}{}", std::env::consts::EXE_SUFFIX);
        std::fs::write(debug.join(bin), b"").unwrap();
    }
}

// TEST_POINT: kebab-case folder names become spaced display names
#[test]
fn folder_names_become_display_names() {
    assert_eq!(display_name("audio-recorder"), "Audio Recorder");
    assert_eq!(display_name("task-manager"), "Task Manager");
    assert_eq!(display_name("git"), "Git");
}

// TEST_POINT: discovery lists apps/ in name order, skips Start and folders without a package, and finds the exe in the shared target/ only when present
#[test]
fn scan_root_discovers_apps() {
    let temp = TempDir::new("scan_root");
    let root = &temp.0;
    std::fs::write(root.join("Cargo.toml"), "[workspace]\n").unwrap();
    app(root, "start", "start", true);
    app(root, "task-manager", "task_manager", false);
    app(root, "audio-recorder", "audio-recorder", true);
    std::fs::create_dir_all(root.join(APPS_DIR).join("ghost")).unwrap();

    assert!(is_root(root));
    let items = scan_root(root);
    let names: Vec<&str> = items.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names, ["Audio Recorder", "Task Manager"]);
    let expected = format!("audio-recorder{}", std::env::consts::EXE_SUFFIX);
    match &items[0].target {
        Target::NobsApp { exe: Some(exe), .. } => {
            assert!(exe.ends_with(&expected), "{exe}")
        }
        other => panic!("{other:?}"),
    }
    assert!(newest_exe(&root.join("target"), "task_manager").is_none());
}

// TEST_POINT: a folder without apps/ is not a root and yields no apps instead of failing
#[test]
fn scan_root_tolerates_missing_apps_dir() {
    let temp = TempDir::new("no_apps");
    assert!(!is_root(&temp.0));
    assert!(scan_root(&temp.0).is_empty());
}
