use super::citing::told;
use crate::desk::Note;
use crate::desk::tests::Room;
use crate::desk::tests::composing::{failed, prompts};
use crate::link::intent::Intent;
use crate::thread::ThreadId;

const COMMENT: &str = "Why before?";
const SENT: &str = "**Citation 1**, from a reply of Fake agent:\n\n\
    > Rows\n\n\
    Why before?\n\n\
    **Message:**\n\n\
    Change it.";

impl Room {
    fn quits_unread(mut self) -> Self {
        self.desk.save_now(ThreadId(1));
        let Self { desk, scratch, .. } = self;
        drop(desk);
        Self::in_data(scratch, None)
    }
}

fn cited() -> Room {
    let mut room = told();
    room.cites_reply("Rows");
    room.comments(0, COMMENT);
    room
}

fn quotes(quotes: &[(&str, &str)]) -> Vec<(String, String)> {
    let quotes = quotes.iter();
    quotes
        .map(|(quote, comment)| (quote.to_string(), comment.to_string()))
        .collect()
}

#[test]
fn a_refused_message_comes_back_as_citations_and_text_in_front_of_new_ones() {
    let mut room = cited();
    room.says("Change it.");
    assert_eq!(prompts(&room.to_agents()), [SENT]);
    room.cites_reply("drawn");
    room.does(Intent::Typed(room.typed_in(1, "And more.")));
    room.hears(1, failed(false));

    let all = quotes(&[("Rows", COMMENT), ("drawn", "")]);
    assert_eq!(room.cited(), all);
    assert_eq!(room.composed().1, "Change it.\nAnd more.");
    let mut room = room.quits();
    assert_eq!(room.cited(), all);
    assert_eq!(room.composed().1, "Change it.\nAnd more.");
}

#[test]
fn a_message_that_is_stopped_before_it_goes_comes_back_with_its_citations() {
    let mut room = cited().quits();
    assert_eq!(room.cited(), quotes(&[("Rows", COMMENT)]));
    room.says("Change it.");
    assert!(prompts(&room.to_agents()).is_empty());
    assert_eq!(room.cited(), []);
    room.does(Intent::Stop { thread: 1 });
    assert_eq!(room.cited(), quotes(&[("Rows", COMMENT)]));
    assert_eq!(room.composed().1, "Change it.");
}

#[test]
fn citations_sent_while_the_conversation_is_read_wait_with_their_text() {
    let mut room = cited().quits_unread();
    room.send(1, "Change it.");
    room.types(1, "next");
    let unsent = room.talk().unsent();
    assert_eq!(unsent.text, "Change it.\nnext");
    assert_eq!(unsent.citations.len(), 1);
    assert_eq!(room.citations(), []);
    room.read();
    room.pump();
    assert_eq!(room.sent().last().map(String::as_str), Some(SENT));
    assert_eq!(room.talk().unsent().citations, []);
}

#[test]
fn a_conversation_that_cannot_be_read_gives_the_citations_back_once() {
    let mut room = cited().quits_unread();
    room.send(1, "Change it.");
    let kept = Box::new(Err("damaged".to_string()));
    let thread = ThreadId(1);
    room.desk.take(Note::Kept { thread, kept });
    assert_eq!(room.cited(), quotes(&[("Rows", COMMENT)]));
    assert_eq!(room.composed().1, "Change it.");
}

#[test]
fn a_message_with_citations_that_waited_at_the_end_is_back_once() {
    let mut room = cited().quits();
    room.says("Change it.");
    room.desk.save_now(ThreadId(1));
    let mut room = room.restart();
    for _ in 0..2 {
        assert_eq!(room.cited(), quotes(&[("Rows", COMMENT)]));
        assert_eq!(room.composed().1, "Change it.");
        room = room.quits();
    }
}

#[test]
fn a_waiting_message_shows_its_text_and_counts_its_citations() {
    let mut room = cited();
    room.starts_turn("first");
    assert_eq!(room.cited(), []);
    room.cites_reply("drawn");
    room.says("second");
    let waiting = room.message_box().queue.messages;
    let [waiting] = &waiting[..] else {
        panic!("one message");
    };
    assert_eq!(waiting.text, "second");
    assert_eq!(waiting.about.as_deref(), Some("1 citation"));
}
