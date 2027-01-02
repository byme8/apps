use super::{PAGE, Room};
use crate::desk::tests::support::{ended, said};
use crate::link::around::side_panel::SidePanelAct;
use crate::link::intent::Intent;
use crate::server::harness_call::{HarnessCall, ShownPage};
use crate::thread::ThreadId;
use crate::thread::pins::{By, What};
use crate::thread::transcript::Content;

const REPLY: &str = "\n## Release steps\n\nBuild, then sign.\n";

impl Room {
    fn shows(&mut self, call: u64, title: &str, pin: bool) {
        let page = ShownPage {
            title: title.to_string(),
            html: Some("<p>map</p>".to_string()),
            path: None,
            pin,
        };
        let thread = ThreadId(self.thread());
        self.desk.called(thread, call, HarnessCall::ShowPage(page));
    }

    fn page_answer(&mut self, title: &str, pin: bool) -> String {
        self.shows(1, title, pin);
        let packed = self.packed();
        self.desk.take(packed);
        let mut answers = self.answers();
        answers.pop().expect("an answer").1
    }

    fn on_panel(&mut self, act: SidePanelAct) {
        let thread = self.thread();
        self.does(Intent::SidePanel { thread, act });
    }

    fn replied(&mut self) -> u64 {
        self.starts_turn("go");
        let thread = self.thread();
        self.hears(thread, said(REPLY));
        self.hears(thread, ended());
        let entries = self.talk().thread.transcript().entries().iter();
        let mut texts = entries.filter(|entry| match &entry.content {
            Content::Text(text) => text.text == REPLY,
            _ => false,
        });
        texts.next().expect("the reply").key
    }

    fn pin_note(&mut self, entry: u64, name: &str) {
        let name = name.to_string();
        self.on_panel(SidePanelAct::PinNote { entry, name });
    }

    fn pins(&self) -> Vec<(String, By, What)> {
        let pins = self.talk().thread.pins().by_name().into_iter();
        pins.map(|pin| (pin.name.clone(), pin.by, pin.what.clone()))
            .collect()
    }

    fn page_keys(&self) -> Vec<u64> {
        self.pages().iter().map(|page| page.entry).collect()
    }
}

fn note(entry: u64) -> What {
    What::Note {
        text: REPLY.trim().to_string(),
        entry: Some(entry),
    }
}

#[test]
fn a_newer_page_of_the_same_title_takes_the_pin() {
    let mut room = Room::with(1, Some(1));
    assert!(!room.page_answer("Project map", false).contains("pinned"));
    assert!(room.pins().is_empty());

    assert!(
        room.page_answer("Project map", true)
            .contains("reply and pinned.")
    );
    let replaced = room.page_answer("project  MAP", false);
    assert!(replaced.contains("and pinned in place of the older one."));

    let entry = room.page_keys()[2];
    let pin = ("project MAP".to_string(), By::Agent, What::Page { entry });
    assert_eq!(room.pins(), [pin]);
}

#[test]
fn a_page_that_is_ready_after_a_newer_one_leaves_it_the_pin() {
    let mut room = Room::with(1, Some(1));
    room.shows(1, "Project map", true);
    let first = room.packed();
    room.shows(2, "Project map", true);
    let second = room.packed();
    room.desk.take(second);
    room.desk.take(first);

    let answers = room.answers();
    assert!(
        answers[1]
            .1
            .contains("The pin shows a newer page of that title.")
    );
    let entry = *room.page_keys().last().expect("two pages");
    let pin = ("Project map".to_string(), By::Agent, What::Page { entry });
    assert_eq!(room.pins(), [pin]);
}

#[test]
fn a_page_that_fails_leaves_the_pin_as_it_was() {
    let mut room = Room::with(1, Some(1));
    room.page_answer("Build time", true);
    let before = room.pins();
    room.call(2, PAGE);
    let packed = room.packed();
    room.desk.take(packed);

    assert!(room.answers()[0].2);
    assert_eq!(room.pins(), before);
}

#[test]
fn a_page_of_the_user_stays_theirs_when_a_newer_one_takes_the_pin() {
    let mut room = Room::with(1, Some(1));
    room.page_answer("Project map", false);
    let entry = room.page_keys()[0];
    room.on_panel(SidePanelAct::PinPage { entry });
    room.page_answer("Project map", true);

    let entry = room.page_keys()[1];
    let pin = ("Project map".to_string(), By::User, What::Page { entry });
    assert_eq!(room.pins(), [pin]);
}

#[test]
fn a_note_keeps_its_name_from_pages_and_from_other_notes() {
    let mut room = Room::with(1, Some(1));
    let entry = room.replied();
    room.pin_note(entry, "  ");
    assert!(room.pins().is_empty());
    room.pin_note(entry, " Release   steps ");
    room.pin_note(entry, "release steps");
    let refused = room.page_answer("Release steps", true);

    assert!(refused.contains("It is not pinned: a note has that name."));
    let page = room.page_keys()[0];
    room.on_panel(SidePanelAct::PinPage { entry: page });
    let pin = ("Release steps".to_string(), By::User, note(entry));
    assert_eq!(room.pins(), [pin]);
}

#[test]
fn an_unpin_for_an_older_page_leaves_the_newer_one_pinned() {
    let mut room = Room::with(1, Some(1));
    room.page_answer("Project map", true);
    room.page_answer("Project map", false);
    let [older, newer] = room.page_keys()[..] else {
        panic!("two pages");
    };
    let name = "Project map".to_string();
    let entry = Some(older);
    room.on_panel(SidePanelAct::Unpin {
        name: name.clone(),
        entry,
    });
    assert_eq!(room.pins().len(), 1);

    let entry = Some(newer);
    room.on_panel(SidePanelAct::Unpin { name, entry });
    assert!(room.pins().is_empty());
}

#[test]
fn pins_are_there_after_a_restart() {
    let mut room = Room::with(1, Some(1));
    let entry = room.replied();
    room.pin_note(entry, "Release steps");
    room.page_answer("Project map", true);
    let before = room.pins();
    assert_eq!(before.len(), 2);

    let mut room = room.restart();
    room.goes_to(1);
    while !room.talk().is_read() {
        let note = room.notes.recv_timeout(super::LONGEST_WAIT);
        room.note(note.expect("the conversation"));
    }
    assert_eq!(room.pins(), before);
}
