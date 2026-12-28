use std::fs;

use super::{Room, address, note, refused};
use crate::link::around::large::View;
use crate::link::intent::Intent;
use crate::store::pages::PageFile;
use crate::thread::ThreadId;

const PAGE: &str = "page.html";
const CHANGED: &str = "Changed since it was shown";
const SHOWN_COPY: &str = "The file is gone. This is the page as it was shown.";
const LAST_VERSION: &str = "The file is gone. This is its last version.";
const NO_COPY: &str = "This page is no longer on disk";

fn copy_of(room: &Room, entry: u64) -> std::path::PathBuf {
    let thread = ThreadId(room.thread());
    PageFile { thread, entry }.path(room.desk.store.folder())
}

fn with_page(html: &str) -> (Room, u64) {
    let mut room = Room::new();
    room.scratch.write(PAGE, html);
    let entry = room.shows_page(Some(PAGE), None);
    (room, entry)
}

#[test]
fn a_page_opens_as_its_file_is_now_and_says_when_it_changed() {
    let (mut room, entry) = with_page("<p>first</p><img src=gone.png>");
    let view = room.opens_page(entry);
    assert_eq!(note(&view), None);
    let large = room.large().expect("a large view");
    assert_eq!(large.title, "Build time");
    assert_eq!(large.path.as_deref(), room.scratch.file(PAGE).to_str());
    assert!(room.page_text(&view).expect("a page").contains("first"));

    room.scratch.write(PAGE, "<p>of another thread</p>");
    let now = room.until(|now| address(now) != address(&view));
    assert_eq!(note(&now), Some(CHANGED));
    assert!(room.page_text(&now).expect("a page").contains("another"));
    let copy = fs::read_to_string(copy_of(&room, entry)).expect("the copy");
    assert!(copy.contains("first"));
    assert_eq!(room.shown_number(), large.number);
}

#[test]
fn a_picture_that_changed_makes_the_page_another() {
    let mut room = Room::new();
    room.scratch.write("a.svg", "<svg/>");
    room.scratch.write(PAGE, "<img src=a.svg>");
    let entry = room.shows_page(Some(PAGE), None);
    assert_eq!(note(&room.opens_page(entry)), None);

    room.scratch.write("a.svg", "<svg></svg>");
    room.until_noted(CHANGED);
}

#[test]
fn a_page_whose_file_is_gone_is_shown_as_it_was() {
    let (mut room, entry) = with_page("<p>first</p>");
    room.opens_page(entry);
    room.delete(PAGE);
    let kept = room.until_noted(SHOWN_COPY);
    let copy = room.desk.shelf.address_of(&copy_of(&room, entry));
    assert_eq!(Some(kept), copy);

    room.scratch.write(PAGE, "<p>second</p>");
    room.until_noted(CHANGED);

    room.delete(PAGE);
    let view = room.opens_page(entry);
    assert_eq!(note(&view), Some(SHOWN_COPY));
    fs::remove_file(copy_of(&room, entry)).expect("the copy");
    assert_eq!(room.opens_page(entry), refused(NO_COPY));
}

#[test]
fn a_page_whose_copy_is_gone_is_shown_from_its_file() {
    let (mut room, entry) = with_page("<p>first</p>");
    fs::remove_file(copy_of(&room, entry)).expect("the copy");
    assert_eq!(note(&room.opens_page(entry)), None);
}

#[test]
fn a_page_without_a_file_is_shown_from_its_copy() {
    let mut room = Room::new();
    let entry = room.shows_page(None, Some("<p>given</p>"));
    let view = room.opens_page(entry);
    assert_eq!(note(&view), None);
    assert_eq!(room.large().expect("a large view").path, None);
    assert!(room.page_text(&view).expect("a page").contains("given"));

    fs::remove_file(copy_of(&room, entry)).expect("the copy");
    let number = room.shown_number();
    room.intend(Intent::ReloadLarge { number });
    assert_eq!(room.view(), refused(NO_COPY));
}

#[test]
fn a_file_opens_by_each_of_its_names() {
    let mut room = Room::new();
    room.scratch.write("a b.html", "<p>file</p>");
    let file = room.scratch.file("a b.html");
    let plain = file.display().to_string();
    for named in [
        "a b.html",
        &plain,
        &format!("file://{}", plain.replace(' ', "%20")),
    ] {
        let view = room.opens_file(named);
        assert_eq!(note(&view), None, "{named}");
        let large = room.large().expect("a large view");
        assert_eq!(
            (&*large.title, large.path.as_ref()),
            ("a b.html", Some(&plain))
        );
    }
}

#[test]
fn a_file_that_cannot_be_shown_says_why() {
    let mut room = Room::new();
    room.scratch.write(".b.html", "<p>");
    room.scratch.write("b.txt", "text");
    let gone = format!(
        "{} was not found.",
        room.scratch.file("gone.html").display()
    );
    for (path, why) in [
        ("gone.html", &*gone),
        (".b.html", "The file is hidden or in a hidden folder."),
        ("b.txt", "The path must name an .html file."),
    ] {
        assert_eq!(room.opens_file(path), refused(why));
    }
    room.opens_file("gone.html");
    room.scratch.write("gone.html", "<p>there</p>");
    room.until(|view| matches!(view, View::Document { .. }));
}

#[test]
fn a_file_that_goes_away_stays_as_it_was_last() {
    let mut room = Room::new();
    room.scratch.write(PAGE, "<p>last</p>");
    let view = room.opens_file(PAGE);
    room.delete(PAGE);
    assert_eq!(room.until_noted(LAST_VERSION), address(&view));
    assert!(room.page_text(&view).expect("a page").contains("last"));
}

#[test]
fn the_last_two_versions_are_kept_and_none_after_closing() {
    let mut room = Room::new();
    room.scratch.write(PAGE, "<p>0</p>");
    let mut views = vec![room.opens_file(PAGE)];
    for version in 1..4 {
        room.scratch
            .write(PAGE, &format!("<p>version {version}</p>"));
        let last = address(&views[version - 1]);
        views.push(room.until(|view| address(view) != last));
    }
    let given: Vec<bool> = views.iter().map(|v| room.page_text(v).is_some()).collect();
    assert_eq!(given, [false, false, true, true]);

    let number = room.shown_number();
    room.intend(Intent::CloseLarge { number: number - 1 });
    assert!(room.large().is_some());
    room.intend(Intent::CloseLarge { number });
    assert_eq!(room.large(), None);
    assert!(views.iter().all(|view| room.page_text(view).is_none()));
}

#[test]
fn a_view_belongs_to_the_thread_that_is_shown() {
    let mut room = Room::with(2, Some(1));
    fs::create_dir_all(room.scratch.file("project")).expect("the project");
    room.scratch.write("project/page.html", "<p>one</p>");
    room.goes_to(1);
    room.opens_file(PAGE);
    room.goes_to(1);
    let view = room.view();
    let path = PAGE.to_string();
    room.intend(Intent::OpenFile { thread: 2, path });
    assert_eq!(room.view(), view);

    room.goes_to(2);
    assert_eq!(room.large(), None);
    assert_eq!(room.page_text(&view), None);

    let path = PAGE.to_string();
    room.intend(Intent::OpenFile { thread: 1, path });
    room.intend(Intent::OpenPage {
        thread: 2,
        entry: 77,
    });
    assert_eq!(room.large(), None);
}
