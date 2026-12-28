mod adding;
mod agents;
mod files;
mod folders;
mod inserting;
mod leaving;
mod options;
mod pictures;
mod queue;
mod sending;
mod support;

pub(super) use support::{failed, prompts};

use super::{LONGEST_WAIT, Room};
use crate::desk::{Note, WindowName};
use crate::harness::NotReady;
use crate::link::intent::{Intent, Typed};
use crate::link::standing::Composed;
use crate::thread::ThreadId;
use crate::thread::transcript::{Content, Speaker};

impl Room {
    pub(super) fn written(&self, composed: u32, text: &str) -> Typed {
        Typed {
            thread: self.thread(),
            composed,
            text: text.to_string(),
        }
    }

    pub(super) fn send(&mut self, composed: u32, text: &str) {
        self.intend(Intent::Send(self.written(composed, text)));
    }

    pub(super) fn types(&mut self, composed: u32, text: &str) {
        self.intend(Intent::Typed(self.written(composed, text)));
    }

    pub(super) fn read(&mut self) {
        let notes = std::iter::from_fn(|| self.notes.recv_timeout(LONGEST_WAIT).ok());
        let mut kept = notes.filter(|note| matches!(note, Note::Kept { .. }));
        let kept = kept.next().expect("the stored conversation");
        self.desk.take(kept);
    }

    fn fails_to_start(&mut self) {
        let talk = self.talk_mut();
        talk.not_ready(NotReady::CliMissing);
    }

    pub(super) fn composed(&self) -> (u32, String) {
        let talk = self.talk();
        let Composed { number, text, .. } = talk.draft.composed();
        (number, text)
    }

    pub(super) fn given(&self) -> Vec<(u32, String)> {
        let talk = self.talk();
        let given = talk.draft.composed().given.into_iter();
        given.map(|given| (given.number, given.text)).collect()
    }

    pub(super) fn unsent(&self) -> String {
        self.talk().unsent().text
    }

    pub(super) fn sent(&self) -> Vec<String> {
        let talk = self.talk();
        let entries = talk.thread.transcript().entries().iter();
        let texts = entries.filter_map(|entry| match &entry.content {
            Content::Text(text) if text.speaker == Speaker::User => Some(text.text.clone()),
            _ => None,
        });
        texts.collect()
    }
}

#[test]
fn text_of_another_thread_is_dropped_and_text_of_a_late_answer_is_taken() {
    let mut room = Room::new();
    room.types(1, "here");
    let elsewhere = Typed {
        thread: room.thread() + 1,
        ..room.written(1, "elsewhere")
    };
    room.intend(Intent::Typed(elsewhere.clone()));
    room.intend(Intent::Send(elsewhere));
    assert_eq!(room.unsent(), "here");

    let typed = Some(room.written(1, "here and later"));
    room.desk
        .intend(WindowName::Main, Intent::Flushed { number: 9, typed });
    assert_eq!(room.unsent(), "here and later");
}

#[test]
fn two_messages_sent_while_the_conversation_is_read_are_both_kept_once() {
    let mut room = Room::new();
    room.types(1, "one");
    room.send(1, "one");
    room.send(1, "two");
    room.types(1, "three");
    assert_eq!(room.unsent(), "one\ntwo\nthree");
    room.read();

    assert_eq!(room.sent(), ["one"]);
    assert_eq!(room.queued(), ["two"]);
    assert_eq!(room.composed(), (1, "three".to_string()));
}

#[test]
fn a_conversation_that_cannot_be_read_gives_each_message_back_once() {
    let mut room = Room::new();
    room.types(1, "one");
    room.send(1, "one");
    room.send(1, "two");
    room.types(1, "three");
    let thread = ThreadId(room.thread());
    let kept = Box::new(Err("damaged".to_string()));
    room.desk.take(Note::Kept { thread, kept });

    assert_eq!(room.sent(), [""; 0]);
    assert_eq!(room.composed().1, "one\ntwo\nthree");
}

#[test]
fn what_is_typed_while_a_message_is_given_back_does_not_replace_it() {
    let mut room = Room::new();
    room.read();
    room.send(1, "back");
    room.types(1, "ne");
    room.fails_to_start();
    assert_eq!(room.composed(), (2, "back\nne".to_string()));
    assert_eq!(room.given(), [(2, "back".to_string())]);

    room.types(1, "new");
    assert_eq!(room.composed(), (3, "back\nnew".to_string()));
    room.types(1, "newer");
    assert_eq!(room.composed(), (4, "back\nnewer".to_string()));
    assert_eq!(room.unsent(), "back\nnewer");

    room.types(4, "newest");
    assert_eq!(room.composed(), (4, "newest".to_string()));
    assert_eq!(room.given(), []);
}

#[test]
fn a_message_sent_while_another_is_given_back_goes_and_the_other_stays() {
    let mut room = Room::new();
    room.read();
    room.send(1, "back");
    room.fails_to_start();
    let thread = room.thread();
    room.intend(Intent::Retry { thread });
    room.send(1, "next");

    assert_eq!(room.sent(), ["next"]);
    assert_eq!(room.composed(), (3, "back".to_string()));
}

#[test]
fn a_message_that_cannot_go_stands_after_the_one_given_back() {
    let mut room = Room::new();
    room.read();
    room.send(1, "back");
    room.fails_to_start();
    room.send(1, "next");

    assert_eq!(room.sent(), [""; 0]);
    assert_eq!(room.composed().1, "back\nnext");
    room.types(1, "more");
    assert_eq!(room.composed().1, "back\nnext\nmore");
}
