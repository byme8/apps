use gpui::TestAppContext;
use serde_json::json;

use super::app::{App, launch};
use super::fixture::{Folder, saved, thread};

const REVIEW: &str = "picker row \"/review\" selected";
const PLAN: &str = "picker row \"/план\" selected";

fn with_commands(cx: &TestAppContext, folder: &Folder) -> App {
    let mut app = launch(cx, folder);
    app.wake();
    let command = |name: &str| json!({ "name": name, "description": "", "hint": null });
    let commands = json!([command("review"), command("clear"), command("план")]);
    app.update(1, json!({ "event": "commands", "data": commands }));
    app
}

fn with_files(cx: &TestAppContext) -> (Folder, App) {
    let folder = Folder::new(&saved(0, &[]));
    for name in ["my file.txt", "звіт за рік.txt", "rows.ts"] {
        folder.write(name);
    }
    let mut start = saved(1, &[1]);
    start.threads = vec![thread(1, &folder.work())];
    folder.save(&start);
    let app = launch(cx, &folder);
    (folder, app)
}

fn has_rows(app: &mut App) -> bool {
    app.shown().contains("picker row")
}

#[gpui::test]
fn enter_picks_a_command_and_does_not_send_it(cx: &mut TestAppContext) {
    // TEST_POINT: a command often needs words after it, so the pick only writes it
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = with_commands(cx, &folder);

    app.type_text("/rev");
    assert!(app.shows(REVIEW));
    app.press("enter");

    assert_eq!(app.message(), "/review ");
    assert!(!has_rows(&mut app));
    assert!(app.told("prompt", "text").is_empty());
    app.type_text("src");
    app.press("enter");
    assert_eq!(app.told("prompt", "text"), [json!("/review src")]);
}

#[gpui::test]
fn escape_closes_the_commands_and_keeps_the_text(cx: &mut TestAppContext) {
    // TEST_POINT: a message that begins with a slash can be written without the picker
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = with_commands(cx, &folder);

    app.type_text("/rev");
    app.press("escape");

    assert!(!has_rows(&mut app));
    assert_eq!(app.message(), "/rev");
    app.press("enter");
    assert_eq!(app.told("prompt", "text"), [json!("/rev")]);
}

#[gpui::test]
fn a_command_with_a_cyrillic_name_is_found_in_any_case(cx: &mut TestAppContext) {
    // TEST_POINT: the user's own commands may have Ukrainian names
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = with_commands(cx, &folder);

    app.type_text("/ПЛ");
    assert!(app.shows(PLAN));
    app.press("enter");

    assert_eq!(app.message(), "/план ");
}

#[gpui::test]
fn a_file_with_a_space_in_its_name_is_written_in_quotes(cx: &mut TestAppContext) {
    // TEST_POINT: without quotes the agent would read only the first word of the name
    let (_folder, mut app) = with_files(cx);

    app.type_text("Look at @my");
    app.wait("the file is not offered", |app| {
        app.shows("picker row \"my file.txt\" selected")
    });
    app.press("enter");

    assert_eq!(app.message(), "Look at @\"my file.txt\" ");
    assert!(app.told("prompt", "text").is_empty());
}

#[gpui::test]
fn a_file_with_a_cyrillic_name_is_found_and_sent(cx: &mut TestAppContext) {
    // TEST_POINT: positions in the text are in bytes, and a letter of two bytes must not break the pick
    let (_folder, mut app) = with_files(cx);

    app.type_text("Глянь @звіт");
    app.wait("the file is not offered", |app| {
        app.shows("picker row \"звіт за рік.txt\" selected")
    });
    app.press("enter");
    app.type_text("і виправ");
    app.press("enter");

    let sent = "Глянь @\"звіт за рік.txt\" і виправ";
    assert_eq!(app.told("prompt", "text"), [json!(sent)]);
}

#[gpui::test]
fn escape_closes_the_files_and_keeps_the_text(cx: &mut TestAppContext) {
    // TEST_POINT: "@" is also written in an address, and Enter after Escape must send the text
    let (_folder, mut app) = with_files(cx);

    app.type_text("Ask @ro");
    app.wait("the file is not offered", has_rows);
    app.press("escape");

    assert!(!has_rows(&mut app));
    assert_eq!(app.message(), "Ask @ro");
    app.press("enter");
    assert_eq!(app.told("prompt", "text"), [json!("Ask @ro")]);
}
