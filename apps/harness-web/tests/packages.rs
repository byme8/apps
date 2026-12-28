#[path = "../build/packages.rs"]
mod packages;

use std::fs;
use std::path::{Path, PathBuf};

use packages::outdated;

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let own = format!("harness-packages-{}-{name}", std::process::id());
        let folder = Self(std::env::temp_dir().join(own));
        folder.holds("package.json", r#"{ "dependencies": { "@a/b": "1.2.0" } }"#);
        folder.locks("2.0.0");
        folder.has("node_modules/@a/b", "1.2.0");
        folder.has("node_modules/@a/b/node_modules/c", "2.0.0");
        folder.has("node_modules/wasm", "0.9.0");
        folder.has("node_modules/wasm2/node_modules/e", "0.9.0");
        folder
    }

    fn holds(&self, file: &str, text: &str) {
        let file = self.0.join(file);
        fs::create_dir_all(file.parent().expect("a folder")).expect("the folder");
        fs::write(file, text).expect("the file");
    }

    fn has(&self, package: &str, version: &str) {
        let text = format!(r#"{{ "version": "{version}" }}"#);
        self.holds(&format!("{package}/package.json"), &text);
    }

    fn locks(&self, version: &str) {
        let lines = [
            r#"{ "packages": {"#.to_string(),
            r#"    "@a/b": ["@a/b@1.2.0", "", {}, "sha512-1=="],"#.to_string(),
            format!(r#"    "@a/b/c": ["c@{version}", "", {{}}, "sha512-2=="],"#),
            r#"    "wasm": ["wasm@1.0.0", "", { "cpu": "none" }, "sha512-3=="],"#.to_string(),
            r#"    "wasm2/d": ["d@1.0.0", "", { "bundled": true }, "sha512-4=="],"#.to_string(),
            r#"    "wasm2/e": ["e@1.0.0", "", {}, "sha512-5=="],"#.to_string(),
            "} }".to_string(),
        ];
        self.holds("bun.lock", &lines.join("\n"));
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn packages_as_the_lock_names_them_are_up_to_date() {
    assert_eq!(outdated(&Folder::new("same").0), None);
    let own = Path::new(env!("CARGO_MANIFEST_DIR"));
    assert_eq!(outdated(&own.join("web")), None);
    assert_eq!(outdated(&own.join("server")), None);
}

#[test]
fn a_changed_lock_is_noticed_also_deep_inside() {
    let folder = Folder::new("lock");
    folder.locks("2.0.1");
    assert_eq!(outdated(&folder.0).as_deref(), Some("@a/b/c"));
}

#[test]
fn a_changed_package_file_is_noticed() {
    let folder = Folder::new("package");
    for wanted in [r#""@a/b": "1.3.0""#, r#""@a/b": "1.2.0", "new": "1.0.0""#] {
        folder.holds(
            "package.json",
            &format!(r#"{{ "dependencies": {{ {wanted} }} }}"#),
        );
        assert!(outdated(&folder.0).is_some(), "{wanted}");
    }
}
