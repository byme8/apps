use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use super::GitApp;

const PREFIX: &str = "harness-git-app-test-";
const SCRIPT: &str = "#!/bin/sh\n{ pwd -P; printf '%s\\n' \"$@\"; } > \"$0.asked\"\n";

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let is_own = self
            .0
            .starts_with(std::env::temp_dir().canonicalize().unwrap_or_default())
            && self
                .0
                .file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with(PREFIX));
        if is_own {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

#[test]
fn git_is_asked_for_the_changes_of_the_repository_and_the_first_changed_file() {
    // TEST_POINT: the click on the changes must open Git where the changes are
    let name = format!("{PREFIX}{}", std::process::id());
    let path = std::env::temp_dir().join(name);
    std::fs::create_dir_all(&path).expect("a folder of the test's own");
    let scratch = Scratch(path.canonicalize().expect("the folder"));
    let program = scratch.0.join("stand-in");
    std::fs::write(&program, SCRIPT).expect("a stand-in for Git");
    let runs = std::fs::Permissions::from_mode(0o700);
    std::fs::set_permissions(&program, runs).expect("a program");
    let git = GitApp {
        program: program.clone(),
        root: scratch.0.clone(),
        first_change: Some("src/a file.rs".to_string()),
    };

    git.show_changes();

    let asked = std::fs::read_to_string(scratch.0.join("stand-in.asked")).expect("a call");
    let root = scratch.0.display().to_string();
    let expected = [
        root.as_str(),
        root.as_str(),
        "--mode",
        "changes",
        "--select",
        "src/a file.rs",
    ];
    assert_eq!(asked.lines().collect::<Vec<_>>(), expected);
}
