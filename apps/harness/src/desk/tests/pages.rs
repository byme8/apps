mod pinned;

use std::fs;
use std::time::{Duration, Instant};

use super::{LONGEST_WAIT, Room};
use crate::desk::Note;
use crate::desk::showing::{LEAVES, LONGEST, STOPPED, TOO_LONG};
use crate::desk::timers::Purpose;
use crate::link::intent::Intent;
use crate::server::command::Command;
use crate::server::harness_call::{Called, HarnessCall, ShownPage};
use crate::store::pages::PageFile;
use crate::thread::ThreadId;
use crate::thread::transcript::Content;

const SERVER_WAIT: Duration = Duration::from_secs(10);
const PAGE: &str = "page.html";

impl Room {
    fn call(&mut self, call: u64, path: &str) {
        let page = ShownPage {
            title: "Build time".to_string(),
            html: None,
            path: Some(path.to_string()),
            pin: false,
        };
        let thread = ThreadId(self.thread());
        self.desk.called(thread, call, HarnessCall::ShowPage(page));
    }

    fn packed(&self) -> Note {
        let notes = std::iter::from_fn(|| self.notes.recv_timeout(LONGEST_WAIT).ok());
        let mut packed = notes.filter(|note| matches!(note, Note::Packed { .. }));
        packed.next().expect("a packed page")
    }

    fn answers(&self) -> Vec<(u64, String, bool)> {
        let commands = self.commands.try_iter();
        let answers = commands.filter_map(|command| match command {
            Command::Called {
                call,
                called: Called { text, failed, .. },
                ..
            } => Some((call, text, failed)),
            _ => None,
        });
        answers.collect()
    }

    fn pages(&self) -> Vec<PageFile> {
        let talk = self.talk();
        let entries = talk.thread.transcript().entries().iter();
        let pages = entries.filter(|entry| matches!(entry.content, Content::Page(_)));
        let thread = talk.id();
        pages
            .map(|entry| PageFile {
                thread,
                entry: entry.key,
            })
            .collect()
    }

    fn files(&self) -> usize {
        fs::read_dir(self.scratch.file("data/pages")).map_or(0, |files| files.count())
    }

    fn refused(&self, call: u64, why: &str) {
        assert_eq!(self.answers(), [(call, why.to_string(), true)]);
        assert!(self.pages().is_empty());
        assert_eq!(self.files(), 0);
    }
}

#[test]
fn a_page_is_shown_as_its_file_was_at_the_call() {
    let mut room = Room::new();
    room.scratch
        .write(PAGE, r#"<p>first</p><img src="gone.png">"#);
    room.call(1, PAGE);
    let packed = room.packed();
    room.scratch.write(PAGE, "<p>second</p>");
    room.desk.take(packed);

    let [(call, text, failed)] = &room.answers()[..] else {
        panic!("one answer");
    };
    assert_eq!((*call, *failed), (1, false));
    assert!(text.contains("is shown") && text.contains("gone.png: it was not found"));
    let [page] = room.pages()[..] else {
        panic!("one page");
    };
    let file = page.path(room.desk.store.folder());
    let kept = fs::read_to_string(&file).expect("the kept page");
    assert!(kept.contains("first"));
    assert!(room.desk.shelf.address_of(&file).is_some());

    fs::remove_file(&file).expect("the kept page");
    assert_eq!(room.desk.shelf.address_of(&file), None);
}

#[test]
fn a_page_that_is_not_there_is_answered_and_shows_nothing() {
    let mut room = Room::new();
    room.call(1, PAGE);
    let packed = room.packed();
    room.desk.take(packed);

    let missing = room.scratch.file(PAGE);
    let why = format!("{} was not found, so nothing was shown.", missing.display());
    room.refused(1, &why);
}

#[test]
fn a_pack_slower_than_the_limit_is_answered_in_time_and_shows_nothing() {
    let mut room = Room::new();
    room.scratch.write(PAGE, "<p>late</p>");
    room.call(1, PAGE);
    let give_up = room.desk.timers.next().expect("a limit");
    assert!(give_up <= Instant::now() + LONGEST);
    const { assert!(LONGEST.as_secs() < SERVER_WAIT.as_secs()) };
    let packed = room.packed();

    let Note::Packed { thread, key, .. } = packed else {
        panic!("a packed page");
    };
    let purpose = Purpose::GiveUpPage(thread, key);
    room.desk.timers.set(purpose, Duration::ZERO);
    room.desk.settle();
    assert_eq!(room.answers(), [(1, TOO_LONG.to_string(), true)]);

    room.desk.take(packed);
    assert!(room.answers().is_empty());
    assert!(room.pages().is_empty());
    assert_eq!(room.files(), 0);
}

#[test]
fn a_stop_by_the_user_gives_up_a_page_that_is_still_packed() {
    let mut room = Room::new();
    room.scratch.write(PAGE, "<p>stopped</p>");
    room.call(1, PAGE);
    let packed = room.packed();
    let thread = room.thread();
    room.intend(Intent::Stop { thread });
    room.desk.take(packed);

    room.refused(1, STOPPED);
}

#[test]
fn calls_before_and_while_leaving_are_answered() {
    let mut room = Room::new();
    room.scratch.write(PAGE, "<p>leaving</p>");
    room.call(1, PAGE);
    let packed = room.packed();
    let (left, _waiting) = flume::bounded(1);
    room.desk.leave(left);
    room.call(2, PAGE);
    room.desk.take(packed);

    let refused = [1, 2].map(|call| (call, LEAVES.to_string(), true));
    assert_eq!(room.answers(), refused);
    assert!(room.pages().is_empty());
    assert_eq!(room.files(), 0);
}
