use gpui::TestAppContext;
use serde_json::{Value, json};

use super::{PEN, PROJECT, second_folder, two_folders};
use crate::e2e::app::{App, SECONDARY, launch};
use crate::e2e::fixture::{Folder, saved};

const DRAFT: &str = "title \"New thread\"";

fn drafts(app: &mut App) -> usize {
    app.shown().lines().filter(|name| *name == DRAFT).count()
}

fn headline(folder: &str) -> String {
    format!("pressable \"Folder: {folder}\"")
}

fn created(app: &mut App) -> Vec<Value> {
    app.told("create", "folder")
}

#[gpui::test]
fn with_one_folder_the_pen_opens_a_draft_at_once(cx: &mut TestAppContext) {
    // TEST_POINT: no list to pick from when there is nothing to pick
    let folder = Folder::new(&saved(1, &[1]));
    let mut app = launch(cx, &folder);

    app.click(PEN);

    assert_eq!(drafts(&mut app), 1);
    assert!(app.shows(&headline(PROJECT)), "{}", app.shown());
}

#[gpui::test]
fn with_two_folders_the_pen_asks_and_opens_the_picked_one(cx: &mut TestAppContext) {
    // TEST_POINT: a thread must not start in a folder the user did not choose
    let folder = Folder::new(&two_folders(&[1]));
    let mut app = launch(cx, &folder);

    app.click(PEN);
    assert_eq!(drafts(&mut app), 0);
    app.type_text("e2e-other");
    app.press("enter");

    assert_eq!(drafts(&mut app), 1);
    assert!(app.shows(&headline("harness-e2e-other")), "{}", app.shown());
}

#[gpui::test]
fn the_key_opens_one_draft_in_the_folder_of_the_open_thread(cx: &mut TestAppContext) {
    // TEST_POINT: pressing the key again must not pile up empty drafts
    let folder = Folder::new(&two_folders(&[2]));
    let mut app = launch(cx, &folder);

    app.press(&format!("{SECONDARY}-n"));
    app.press(&format!("{SECONDARY}-n"));

    assert_eq!(drafts(&mut app), 1);
    assert!(app.shows(&headline("harness-e2e-other")), "{}", app.shown());
}

#[gpui::test]
fn a_draft_moved_to_another_folder_keeps_the_text_and_starts_there(cx: &mut TestAppContext) {
    // TEST_POINT: the folder is changed in the draft without writing the message again
    let folder = Folder::new(&two_folders(&[2]));
    let mut app = launch(cx, &folder);
    app.press(&format!("{SECONDARY}-n"));
    app.type_text("keep me");

    app.click(&headline("harness-e2e-other"));
    app.type_text(PROJECT);
    app.press("enter");

    assert_eq!(app.message(), "keep me");
    assert!(app.shows(&headline(PROJECT)), "{}", app.shown());
    let project = std::env::temp_dir().join(PROJECT);
    assert_eq!(created(&mut app), [json!(second_folder()), json!(project)]);
}
