use std::ffi::OsString;
use std::path::PathBuf;

use crate::{cli, keymap_file, ui::key_table};

struct Scratch {
    dir: PathBuf,
}

impl Scratch {
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("agit_cli_{}_{tag}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Self { dir }
    }

    fn file(&self, name: &str, body: &str) -> OsString {
        let path = self.dir.join(name);
        std::fs::write(&path, body).unwrap();
        path.into_os_string()
    }

    fn missing(&self) -> OsString {
        self.dir.join("missing.yaml").into_os_string()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn run(args: &[&OsString]) -> Option<i32> {
    let owned: Vec<OsString> = args.iter().map(|a| (*a).clone()).collect();
    cli::run(&owned)
}

fn word(s: &str) -> OsString {
    OsString::from(s)
}

fn exit(command: &str, args: &[OsString]) -> i32 {
    let mut all = vec![word(command)];
    all.extend(args.iter().cloned());
    cli::run(&all).unwrap()
}

#[test]
fn other_arguments_are_left_to_the_app() {
    // TEST_POINT: only the check commands and --help are handled here; a path must open the window.
    assert_eq!(run(&[&word("/some/repo")]), None);
    assert_eq!(run(&[]), None);
    assert_eq!(cli::run(&[word("--help")]), Some(0));
}

#[test]
fn check_keys_exit_codes() {
    // TEST_POINT: scripts rely on exit 0 for valid files, 1 for errors and 2 for wrong arguments.
    let s = Scratch::new("keys");
    let defaults = s.file(
        "defaults.yaml",
        &keymap_file::default_text(&key_table::known()),
    );
    let refresh = key_table::table()
        .iter()
        .find(|e| e.title == "Refresh")
        .unwrap()
        .action;
    let up = key_table::table()
        .iter()
        .find(|e| e.title == "Move Up")
        .unwrap()
        .action;
    let over = s.file(
        "over.yaml",
        &format!("bindings:\n  {refresh}: [\"ctrl-j\"]\n"),
    );
    let clash = s.file(
        "clash.yaml",
        &format!("bindings:\n  {refresh}: [\"up\"]\n  {up}: [\"up\"]\n"),
    );
    let unknown = s.file("unknown.yaml", "bindings:\n  agit::Nope: [\"a\"]\n");
    let bad = s.file(
        "bad.yaml",
        &format!("bindings:\n  {refresh}: [\"ctrl-\"]\n"),
    );
    let broken = s.file("broken.yaml", "bindings: [\n");
    assert_eq!(exit("check-keys", &[defaults]), 0);
    assert_eq!(exit("check-keys", &[over]), 0);
    assert_eq!(exit("check-keys", &[clash]), 0);
    assert_eq!(exit("check-keys", &[unknown]), 1);
    assert_eq!(exit("check-keys", &[bad]), 1);
    assert_eq!(exit("check-keys", &[broken]), 1);
    assert_eq!(exit("check-keys", &[s.missing()]), 1);
    assert_eq!(exit("check-keys", &[word("--bogus")]), 2);
    assert_eq!(exit("check-keys", &[s.missing(), word("extra")]), 2);
    assert_eq!(exit("check-keys", &[word("--print-default")]), 0);
    assert_eq!(exit("check-keys", &[word("--print-default"), word("x")]), 2);
}

#[test]
fn check_colors_exit_codes() {
    // TEST_POINT: check-colors follows the same 0, 1, 2 convention as check-keys.
    let s = Scratch::new("colors");
    let defaults = s.file("defaults.yaml", &ui_kit_gpui::syntax_store::default_text());
    let over = s.file("over.yaml", "dark:\n  keyword: \"#112233\"\n");
    let low = s.file("low.yaml", "dark:\n  comment: \"#101010\"\n");
    let role = s.file("role.yaml", "dark:\n  nonsense: \"#112233\"\n");
    let plain = s.file("plain.yaml", "dark:\n  plain: \"#112233\"\n");
    let hex = s.file("hex.yaml", "light:\n  keyword: \"red\"\n");
    let broken = s.file("broken.yaml", "dark: [\n");
    assert_eq!(exit("check-colors", &[defaults]), 0);
    assert_eq!(exit("check-colors", &[over]), 0);
    assert_eq!(exit("check-colors", &[low]), 0);
    assert_eq!(exit("check-colors", &[role]), 1);
    assert_eq!(exit("check-colors", &[plain]), 1);
    assert_eq!(exit("check-colors", &[hex]), 1);
    assert_eq!(exit("check-colors", &[broken]), 1);
    assert_eq!(exit("check-colors", &[s.missing()]), 1);
    assert_eq!(exit("check-colors", &[word("--bogus")]), 2);
    assert_eq!(exit("check-colors", &[word("--print-default")]), 0);
}
