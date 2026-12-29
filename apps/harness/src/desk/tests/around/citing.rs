use serde_json::json;

use super::edit;
use crate::desk::tests::Room;
use crate::desk::tests::composing::prompts;
use crate::desk::tests::support::{ended, said};
use crate::link::around::cited::{Citation, Cited, Citing, LineSide};
use crate::link::change::Row;
use crate::link::intent::Intent;
use crate::server::command::Command;

pub const REPLY: &str = "Rows are measured before they are drawn.";
const REPLY_KEY: u64 = 2;
const EDIT_KEY: u64 = 3;

pub fn told() -> Room {
    let mut room = Room::with(1, Some(1));
    room.starts_turn("go");
    room.hears(1, said(REPLY));
    room.hears(
        1,
        json!({ "event": "tool", "data": edit("a", "one\n2\nthree\n") }),
    );
    room.hears(1, ended());
    room.to_agents();
    room
}

fn lines(side: LineSide, first: u32, last: u32, text: &str) -> Cited {
    Cited::Lines {
        path: "/work/src/list.rs".to_string(),
        side,
        first,
        last,
        text: text.to_string(),
    }
}

impl Room {
    pub fn cites(&mut self, entry: u64, what: Cited) {
        let (thread, comment) = (self.thread(), String::new());
        self.does(Intent::Cite(Citing {
            thread,
            entry,
            what,
            comment,
        }));
    }

    pub fn cites_reply(&mut self, text: &str) {
        let text = text.to_string();
        self.cites(REPLY_KEY, Cited::Reply { text });
    }

    pub fn citations(&mut self) -> Vec<Citation> {
        self.around().citations
    }

    pub fn comments(&mut self, at: usize, text: &str) {
        let citation = self.citations()[at].id;
        let thread = self.thread();
        self.does(Intent::Comment {
            thread,
            citation,
            text: text.to_string(),
        });
    }

    pub fn cited(&mut self) -> Vec<(String, String)> {
        let citations = self.citations().into_iter();
        citations
            .map(|citation| (citation.quote, citation.comment))
            .collect()
    }
}

#[test]
fn citations_with_comments_go_as_one_message_and_are_shown_in_it() {
    let mut room = told();
    room.cites_reply("Rows are measured");
    room.cites(EDIT_KEY, lines(LineSide::New, 2, 3, "two\n2\nthree"));
    room.cites(EDIT_KEY, lines(LineSide::Old, 2, 2, "two"));
    room.comments(0, "Why before?\nTwice.");
    room.comments(1, " Better. ");
    let sources: Vec<String> = room.citations().into_iter().map(|c| c.source).collect();
    assert_eq!(
        sources,
        ["Reply", "list.rs:2\u{2013}3", "list.rs:2 before the edit"]
    );

    room.says("Change it.");
    let sent = "**Citation 1**, from a reply of Fake agent:\n\n\
        > Rows are measured\n\n\
        Why before?\nTwice.\n\n\
        **Citation 2**, from `/work/src/list.rs`, lines 2\u{2013}3:\n\n\
        ```\ntwo\n2\nthree\n```\n\n\
        Better.\n\n\
        **Citation 3**, from `/work/src/list.rs`, line 2 before the edit:\n\n\
        ```\ntwo\n```\n\n\
        **Message:**\n\n\
        Change it.";
    assert_eq!(prompts(&room.to_agents()), [sent]);
    assert_eq!(room.citations(), []);
    let talk = room.talk();
    let entry = talk
        .thread
        .transcript()
        .entries()
        .last()
        .expect("the message");
    let Row::Text { text, cited, .. } = talk.row_in(None, entry, || None) else {
        panic!("a message");
    };
    assert_eq!(text, "Change it.");
    let cited: Vec<_> = cited.iter().map(|c| (c.id, c.is_code)).collect();
    assert_eq!(cited, [(0, false), (1, true), (2, true)]);
}

#[test]
fn citations_go_without_a_message_too_and_a_removed_one_stays_behind() {
    let mut room = told();
    room.says("  ");
    assert!(prompts(&room.to_agents()).is_empty());
    room.cites_reply("Rows");
    room.cites_reply("drawn");
    let (thread, citation) = (1, room.citations()[0].id);
    room.does(Intent::Uncite { thread, citation });
    room.does(Intent::Comment {
        thread,
        citation,
        text: "late".to_string(),
    });
    assert_eq!(room.cited(), [("drawn".to_string(), String::new())]);
    room.says("");
    let sent = "**Citation 1**, from a reply of Fake agent:\n\n> drawn";
    assert_eq!(prompts(&room.to_agents()), [sent]);
}

#[test]
fn only_what_stands_in_the_conversation_can_be_cited() {
    let mut room = told();
    let reply = |text: &str| Cited::Reply {
        text: text.to_string(),
    };
    room.cites(1, reply("go"));
    room.cites(EDIT_KEY, reply("Edit"));
    room.cites(9, reply("nothing"));
    room.cites(REPLY_KEY, reply(" \n"));
    room.cites(REPLY_KEY, lines(LineSide::New, 1, 1, "one"));
    room.cites(EDIT_KEY, lines(LineSide::Old, 2, 3, "two\nthree"));
    room.cites(EDIT_KEY, lines(LineSide::New, 0, 1, "one"));
    room.cites(EDIT_KEY, lines(LineSide::New, 2, 1, "one"));
    room.cites(EDIT_KEY, lines(LineSide::New, 4, 4, "four"));
    let elsewhere = Cited::Lines {
        path: "/work/src/other.rs".to_string(),
        side: LineSide::New,
        first: 1,
        last: 1,
        text: "one".to_string(),
    };
    room.cites(EDIT_KEY, elsewhere);
    assert_eq!(room.citations(), []);
}

#[test]
fn text_that_comes_back_a_citation_and_focus_start_no_agent() {
    let mut room = told();
    room.does(Intent::Typed(room.typed_in(1, "half")));
    let mut room = room.quits();
    assert_eq!(room.composed().1, "half");
    room.cites_reply("Rows");
    room.comments(0, "Why?");
    assert_eq!(room.talk().unsent().citations.len(), 1);
    let starts =
        |command: &Command| matches!(command, Command::Create { .. } | Command::Resume { .. });
    assert!(!room.to_agents().iter().any(starts));
}
