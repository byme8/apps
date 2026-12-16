use super::*;

fn file(name: &str) -> &'static str {
    ICONS[file_index(name)].0
}

fn folder(name: &str, open: bool) -> &'static str {
    ICONS[folder_index(name, open)].0
}

#[test]
fn exact_file_name_beats_the_extension() {
    // TEST_POINT: package.json and tsconfig.json must not fall back to the generic .json icon.
    assert_eq!(file("package.json"), "node");
    assert_eq!(file("tsconfig.json"), "tsconfig");
    assert_eq!(file("data.json"), "brackets-yellow");
    assert_eq!(file(".gitignore"), "git");
}

#[test]
fn files_without_an_exact_name_use_the_extension() {
    // TEST_POINT: Cargo.toml has no name entry, so it takes the .toml icon.
    assert_eq!(file("Cargo.toml"), file("settings.toml"));
    assert_eq!(file("main.rs"), "rust");
}

#[test]
fn longest_extension_wins() {
    // TEST_POINT: x.d.ts is a type-definition file, not a plain .ts file.
    assert_eq!(file("x.d.ts"), "ts-types");
    assert_eq!(file("x.ts"), "ts");
    assert_eq!(file("a.b.d.ts"), "ts-types");
}

#[test]
fn names_match_case_insensitively() {
    // TEST_POINT: Windows file names differ in case from the table's lower-case keys.
    assert_eq!(file("PACKAGE.JSON"), "node");
    assert_eq!(file("Dockerfile"), "docker");
    assert_eq!(file("X.D.TS"), "ts-types");
}

#[test]
fn unknown_names_get_the_default_file_icon() {
    // TEST_POINT: a file nothing matches must still render an icon.
    let default = ICONS[tables().file].0;
    assert_eq!(file("mystery.zzqx"), default);
    assert_eq!(file("noextension_zzqx"), default);
    assert_eq!(file(""), default);
}

#[test]
fn named_folders_get_their_own_icon() {
    // TEST_POINT: src, docs and node_modules are recognisable at a glance; other folders use the plain one.
    assert_eq!(folder("node_modules", false), "folder-node-modules");
    assert_eq!(folder("docs", false), "folder-documents");
    assert_eq!(folder("SRC", false), "folder-orange-code");
    let plain = ICONS[tables().folder].0;
    assert_eq!(folder("zzqx_unknown", false), plain);
    assert_ne!(folder("src", false), plain);
}

#[test]
fn open_folders_fall_back_to_the_closed_icon_when_there_is_no_open_variant() {
    // TEST_POINT: expanding a folder must never fall off the table.
    let t = tables();
    let open_plain = ICONS[t.folder_open.unwrap_or(t.folder)].0;
    assert_eq!(folder("zzqx_unknown", true), open_plain);
    assert_eq!(folder("node_modules", true), folder("node_modules", false));
}
