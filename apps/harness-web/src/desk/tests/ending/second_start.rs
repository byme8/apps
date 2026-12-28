use std::path::PathBuf;
use std::time::Duration;

use crate::desk::Note;
use crate::desk::tests::{LONGEST_WAIT, Room};
use crate::instance::{Start, Wants, start};
use crate::link::intent::{Decision, Intent};
use crate::store::tests::support::Scratch;

const NOT_TOLD: Duration = Duration::from_secs(1);

struct Second(flume::Receiver<Start>);

impl Second {
    fn starts(room: &Room, folder: Option<PathBuf>) -> Self {
        let (answer, started) = flume::bounded(1);
        let data = room.scratch.file("data");
        let wants = folder.map_or(Wants::Front, |folder| Wants::Window {
            folder: Some(folder),
        });
        std::thread::spawn(move || {
            let _ = answer.send(start(&data, &wants));
        });
        Self(started)
    }

    fn is_not_told(&self) {
        let started = self.0.recv_timeout(NOT_TOLD);
        assert!(started.is_err(), "it was told that it is done");
    }

    fn is_done(&self) {
        let started = self.0.recv_timeout(LONGEST_WAIT).expect("an answer");
        assert!(matches!(started, Start::Asked));
    }
}

impl Room {
    fn is_started_again(&mut self, folder: Option<PathBuf>) -> (Second, Note) {
        let requests = self.desk.store.requests().expect("a first one");
        let second = Second::starts(self, folder);
        let asked = requests.recv_timeout(LONGEST_WAIT).expect("a request");
        std::mem::forget(requests);
        (second, Note::Started(asked))
    }
}

#[test]
fn a_second_start_with_a_folder_opens_a_draft_in_it_and_keeps_the_text_of_the_first() {
    let mut room = Room::with(1, Some(1));
    let batches = room.subscribes();
    let folder = room.scratch.file("other");
    let (second, asked) = room.is_started_again(Some(folder.clone()));
    room.note(asked);
    assert_eq!(room.open(), Some(1));
    let shown: Vec<_> = batches.try_iter().collect();
    room.answers_flush(&shown, Some(room.typed_in(1, "just typed")));

    let draft = room.thread();
    assert_ne!(draft, 1);
    assert_eq!(room.record(draft).expect("a draft").folder, folder);
    assert_eq!(room.kept_text(1), "just typed");
    assert_eq!(room.hears_host(), ["come_forward"]);
    second.is_done();
}

#[test]
fn letters_in_a_blank_draft_keep_it_when_a_second_start_wants_its_folder() {
    let mut room = Room::with(1, Some(1));
    let folder = room.scratch.file("project");
    room.does(Intent::New { folder: None });
    let draft = room.thread();
    let batches = room.subscribes();
    let (second, asked) = room.is_started_again(Some(folder));
    room.note(asked);
    let shown: Vec<_> = batches.try_iter().collect();
    room.answers_flush(&shown, Some(room.typed_in(draft, "mine")));
    assert_ne!(room.thread(), draft);
    assert_eq!(room.kept_text(draft), "mine");
    second.is_done();
}

#[test]
fn a_blank_draft_in_the_same_folder_is_used_again() {
    let mut room = Room::with(1, Some(1));
    room.does(Intent::New { folder: None });
    let draft = room.thread();
    let folder = room.scratch.file("project");
    let (second, asked) = room.is_started_again(Some(folder));
    room.note(asked);
    assert_eq!(room.thread(), draft);
    second.is_done();
}

#[test]
fn a_second_start_before_the_list_is_there_waits_for_it() {
    let mut room = Room::before_the_list(Scratch::new(), None);
    let saved = room.desk.store.listed().recv_timeout(LONGEST_WAIT);
    let folder = room.scratch.file("early");
    let (second, asked) = room.is_started_again(Some(folder.clone()));
    room.desk.take(asked);
    assert!(room.hears_host().is_empty());
    room.desk.listed(saved.expect("the list"));
    let draft = room.thread();
    assert_eq!(room.record(draft).expect("a draft").folder, folder);
    second.is_done();
}

#[test]
fn a_second_start_without_a_folder_only_brings_the_window_forward() {
    let mut room = Room::with(1, Some(1));
    let (second, asked) = room.is_started_again(None);
    room.note(asked);
    assert_eq!(room.open(), Some(1));
    assert_eq!(room.hears_host(), ["come_forward"]);
    second.is_done();
}

#[test]
fn a_second_start_during_the_stop_of_a_quit_is_not_answered() {
    let mut room = Room::with(1, Some(1));
    room.starts_turn("go");
    let folder = room.scratch.file("other");
    let (_second, asked) = room.is_started_again(Some(folder));
    let (left, _waiting) = flume::bounded(1);
    room.desk.leave(left);
    room.desk.take(asked);
    assert_eq!(room.open(), Some(1));
    assert!(room.hears_host().is_empty());
}

#[test]
fn a_second_start_while_a_quit_waits_for_the_last_text_is_not_answered() {
    let mut room = Room::with(1, Some(1));
    let batches = room.subscribes();
    room.does(Intent::Quit);
    let (front, asked) = room.is_started_again(None);
    room.note(asked);
    let shown: Vec<_> = batches.try_iter().collect();
    room.answers_flush(&shown, None);
    assert!(room.desk.has_left());
    assert_eq!(room.hears_host(), ["quit by User"]);
    front.is_not_told();
}

#[test]
fn a_quit_right_after_a_second_start_leaves_that_one_unanswered() {
    let mut room = Room::with(1, Some(1));
    let batches = room.subscribes();
    let folder = room.scratch.file("other");
    let (second, asked) = room.is_started_again(Some(folder));
    room.note(asked);
    room.does(Intent::Quit);
    while !room.desk.has_left() {
        let shown: Vec<_> = batches.try_iter().collect();
        room.answers_flush(&shown, None);
    }
    assert_eq!(room.hears_host(), ["quit by User"]);
    second.is_not_told();
    drop(second);
    assert_eq!(room.restart().desk.store.saved().threads.len(), 1);
}

#[test]
fn a_second_start_while_the_question_of_a_quit_stands_is_served() {
    let mut room = Room::with(1, Some(1));
    room.starts_turn("go");
    room.does(Intent::Quit);
    let (second, asked) = room.is_started_again(None);
    room.note(asked);
    second.is_done();
    room.decides(Decision::Cancel);
    let told = room.hears_host();
    assert_eq!(told, ["come_forward", "come_forward", "refuse_quit"]);
}
