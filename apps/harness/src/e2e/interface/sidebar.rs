use gpui::TestAppContext;

use super::{row, two_folders};
use crate::e2e::app::launch;
use crate::e2e::fixture::Folder;

const SEARCH: &str = "Search threads";
const FILTER: &str = "icon button \"U+E268\"";
const EMPTY: &str = "section \"added, 0\"";

#[gpui::test]
fn the_search_shows_matching_threads_and_escape_empties_it(cx: &mut TestAppContext) {
    // TEST_POINT: a thread is found by what the user remembers of it
    let folder = Folder::new(&two_folders(&[1]));
    let mut app = launch(cx, &folder);

    app.click(&format!("text field \"{SEARCH}\" = \"\""));
    app.type_text("other");

    assert!(app.shows(&row(2)));
    assert!(!app.shows(&row(1)));
    app.press("escape");
    assert_eq!(app.field(SEARCH).as_deref(), Some(""));
    assert!(app.shows(&row(1)) && app.shows(&row(2)));
}

#[gpui::test]
fn the_folder_filter_hides_the_others_and_is_kept(cx: &mut TestAppContext) {
    // TEST_POINT: the filter is a setting, not a passing view
    let folder = Folder::new(&two_folders(&[1]));
    let mut app = launch(cx, &folder);

    app.click(FILTER);
    app.type_text("e2e-other");
    app.press("enter");

    assert!(app.shows(&row(2)), "{}", app.shown());
    assert!(!app.shows(&row(1)));
    let mut app = app.restart(cx, &folder);
    assert!(app.shows(&row(2)));
    assert!(!app.shows(&row(1)));
}

#[gpui::test]
fn an_added_folder_without_threads_is_listed_and_kept(cx: &mut TestAppContext) {
    // TEST_POINT: a folder the user added does not vanish because nothing was said in it
    let mut start = two_folders(&[1]);
    start.folders.push("/harness-test/added".into());
    let folder = Folder::new(&start);
    let mut app = launch(cx, &folder);

    assert!(app.shows(EMPTY), "{}", app.shown());
    let mut app = app.restart(cx, &folder);
    assert!(app.shows(EMPTY), "{}", app.shown());
}
