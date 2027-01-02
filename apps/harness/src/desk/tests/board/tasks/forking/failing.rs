use super::{DIRECTION, Led, exporter};
use crate::desk::Note;
use crate::desk::tests::board::{BoardAct, needs_you};
use crate::desk::tests::hand::App;
use crate::link::around::board::{AtBoard, BoardLabel};
use crate::link::intent::Intent;
use crate::thread::ThreadId;

fn unread() -> (Led, u64) {
    let (led, exporter) = exporter();
    let mut led = led.restart();
    led.opens_fork(exporter);
    led.app.room.desk.forget(ThreadId(exporter));
    (led, exporter)
}

#[test]
fn a_conversation_that_cannot_be_read_gives_no_copy_and_the_text_back() {
    let (led, exporter) = exporter();
    let mut led = led.restart();
    let (threads, before) = (led.threads(), led.record(exporter).clone());
    let act = BoardAct::Fork { thread: exporter };
    led.app.room.intend(Intent::Board(AtBoard { act }));
    let kept = Box::new(Err("The file is damaged.".to_string()));
    let thread = ThreadId(exporter);
    led.app.room.desk.take(Note::Kept { thread, kept });
    led.app.settle();
    led.sends_box(DIRECTION);

    assert_eq!(led.threads(), threads);
    assert_eq!(led.record(exporter), &before);
    let note = led.app.room.desk.note().expect("a note");
    assert!(note.is_failure);
    let told = "\u{201C}Exporter\u{201D} was not forked. The file is damaged. Your text is kept";
    assert!(note.text.starts_with(told), "{}", note.text);
    assert_eq!(led.opens_fork(exporter).composed.text, DIRECTION);
}

#[test]
fn a_fork_waits_until_the_original_is_read() {
    let (mut led, exporter) = unread();
    let threads = led.threads();
    led.sends_box(DIRECTION);
    assert_eq!(led.threads().len(), threads.len() + 1);
    assert_eq!(led.agents_of(exporter), 0);
}

#[test]
fn a_fork_that_waits_when_harness_quits_is_a_card_with_the_text_after_it() {
    let (led, exporter) = unread();
    let (main, threads) = (led.main, led.threads());
    let mut room = led.app.room;
    let of_box = super::BOX | exporter;
    room.intend(Intent::Send(room.typed_in(of_box, DIRECTION)));
    let app = App::of(room.quits());

    let mut led = Led { app, main };
    led.app.room.offers_agents(&super::super::AGENTS);
    led.app.settle();
    let now = led.threads();
    let copy = now.into_iter().find(|thread| !threads.contains(thread));
    let copy = copy.expect("the copy");
    assert_eq!(
        led.app.room.card_place(copy),
        needs_you(BoardLabel::Message)
    );
    assert_eq!(led.line(copy), DIRECTION);
    let card = led.app.room.card(copy);
    assert_eq!(card.forked_from.as_deref(), Some("Exporter"));
    assert!(led.sent_to(copy).is_empty());
}

#[test]
fn a_fork_of_a_card_that_is_removed_meanwhile_is_given_up() {
    let (mut led, exporter) = unread();
    let typed = led.app.room.typed_in(super::BOX | exporter, DIRECTION);
    led.app.room.intend(Intent::Send(typed));
    led.app.room.desk.remove(&[ThreadId(exporter)]);
    let threads = led.threads();
    led.app.settle();
    assert_eq!(led.threads(), threads);
    assert!(!led.has_box_of(exporter));
    assert!(!led.app.room.desk.forks.is_due());
}
