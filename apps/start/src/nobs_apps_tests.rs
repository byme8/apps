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

fn project(root: &Path, folder: &str, package: &str, exe: bool) {
    let dir = root.join(folder);
    std::fs::create_dir_all(dir.join("target").join("debug")).unwrap();
    std::fs::write(
        dir.join("Cargo.toml"),
        format!("[package]\nname = \"{package}\"\n"),
    )
    .unwrap();
    if exe {
        let bin = format!("{package}{}", std::env::consts::EXE_SUFFIX);
        std::fs::write(dir.join("target").join("debug").join(bin), b"").unwrap();
    }
}

// TEST_POINT: folder names become spaced display names
#[test]
fn camel_case_is_split() {
    assert_eq!(split_camel("AudioRecorder"), "Audio Recorder");
    assert_eq!(split_camel("TaskManager"), "Task Manager");
    assert_eq!(split_camel("Files"), "Files");
}

// TEST_POINT: discovery reads projects.json, skips Core and Start, and finds the built exe only when present
#[test]
fn scan_root_discovers_apps() {
    let temp = TempDir::new("scan_root");
    let root = &temp.0;
    let manifest = r#"[{"name":"Core","git":"x"},{"name":"Start","git":"x"},
        {"name":"AudioRecorder","git":"x"},{"name":"TaskManager","git":"x"},{"name":"Ghost","git":"x"}]"#;
    std::fs::write(root.join(MANIFEST), manifest).unwrap();
    project(root, "Core", "core", true);
    project(root, "Start", "start", true);
    project(root, "AudioRecorder", "audio-recorder", true);
    project(root, "TaskManager", "task-manager", false);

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
    assert!(matches!(
        &items[1].target,
        Target::NobsApp { exe: None, .. }
    ));
}

// TEST_POINT: a missing or malformed manifest yields no apps instead of failing
#[test]
fn scan_root_tolerates_bad_manifest() {
    let temp = TempDir::new("bad_manifest");
    assert!(scan_root(&temp.0).is_empty());
    std::fs::write(temp.0.join(MANIFEST), "not json").unwrap();
    assert!(scan_root(&temp.0).is_empty());
}
