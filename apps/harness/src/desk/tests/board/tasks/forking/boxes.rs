use super::{BOX, DIRECTION, exporter, working};
use crate::desk::tests::board::BoardAct;
use crate::link::compose::message_box::BoxAct;
use crate::link::intent::Intent;
use crate::server::command::Command;
use crate::store::tests::support::png;
use crate::thread::ThreadId;

const NEW_TASK: BoardAct = BoardAct::NewTask { is_shown: true };

#[test]
fn the_texts_of_two_cards_and_of_the_main_thread_do_not_mix() {
    let (mut led, exporter) = exporter();
    let icons = led.finished("Icons");
    led.goes_to_board();
    assert_eq!(
        led.opens_fork(exporter).fork_of.as_deref(),
        Some("Exporter")
    );
    led.types_in_box("for the exporter");
    assert_eq!(led.opens_fork(icons).composed.text, "");
    led.types_in_box("for the icons");
    led.closes_box();
    led.acts(NEW_TASK);
    let main = led.shown_box().expect("the box");
    assert_eq!((main.fork_of, &*main.composed.text), (None, ""));
    led.types_in_box("for the main agent");
    led.closes_box();

    assert_eq!(led.opens_fork(exporter).composed.text, "for the exporter");
    assert_eq!(led.opens_fork(icons).composed.text, "for the icons");
    led.sends_box("for the icons");
    assert_eq!(led.opens_fork(exporter).composed.text, "for the exporter");
    led.closes_box();
    led.acts(NEW_TASK);
    let main = led.shown_box().expect("the box");
    assert_eq!(main.composed.text, "for the main agent");

    let mut led = led.restart();
    assert_eq!(led.opens_fork(exporter).composed.text, "");
}

#[test]
fn a_box_has_no_agent_and_no_record() {
    let (mut led, exporter) = exporter();
    let threads = led.threads();
    led.opens_fork(exporter);
    led.types_in_box(DIRECTION);
    led.closes_box();
    led.app.room.desk.drop_closed();
    led.app.settle();
    assert!(led.has_box_of(exporter));
    assert_eq!(led.threads(), threads);
    assert!(led.app.room.record(BOX | exporter).is_none());
    assert_eq!(led.agents_of(BOX | exporter), 0);
    assert!(led.app.room.cards().iter().all(|card| card.thread < BOX));
}

#[test]
fn an_empty_box_is_forgotten_when_it_closes() {
    let (mut led, exporter) = exporter();
    led.opens_fork(exporter);
    assert!(led.has_box_of(exporter));
    led.closes_box();
    assert!(!led.has_box_of(exporter));

    led.forks(exporter, DIRECTION);
    assert!(!led.has_box_of(exporter));
    assert_eq!(led.opens_fork(exporter).composed.text, "");
}

#[test]
fn the_box_goes_with_its_card() {
    for is_removed in [false, true] {
        let (mut led, exporter) = exporter();
        led.opens_fork(exporter);
        led.types_in_box(DIRECTION);
        led.app.does(if is_removed {
            Intent::Remove { thread: exporter }
        } else {
            Intent::Settle { thread: exporter }
        });
        assert!(led.shown_box().is_none());
        assert!(!led.has_box_of(exporter));
    }
}

#[test]
fn the_box_follows_its_card_to_another_agent_and_keeps_the_text() {
    let (mut led, exporter) = exporter();
    led.opens_fork(exporter);
    led.types_in_box(DIRECTION);
    led.closes_box();

    led.hands_over(exporter, "able");
    assert_eq!(led.record(exporter).harness, "able");
    led.goes_to_board();
    let card = led.app.room.card(exporter);
    let why = card.no_fork.expect("nothing to copy for this agent");
    assert!(why.contains("no conversation"), "{why}");
    led.acts(BoardAct::Fork { thread: exporter });
    assert!(led.shown_box().is_none());

    led.writes(exporter, "And you?");
    led.ends(exporter);
    led.goes_to_board();
    assert_eq!(led.app.room.card(exporter).no_fork, None);
    let opened = led.opens_fork(exporter);
    assert_eq!(opened.composed.text, DIRECTION);
    let of_box = led.app.room.talk_of(opened.thread);
    assert_eq!(of_box.thread.harness(), "able");
}

#[test]
fn a_picture_of_the_box_moves_to_the_copy() {
    let (mut led, exporter) = exporter();
    let thread = led.opens_fork(exporter).thread;
    led.app.room.intend(Intent::Compose {
        thread,
        act: BoxAct::Upload { number: 1 },
    });
    led.app.room.desk.settle();
    led.app.room.uploads_for(thread, 1, png());
    led.app.room.adds();
    let opened = led.shown_box().expect("the box");
    assert_eq!(opened.message_box.images.len(), 1);

    let before = led.threads();
    led.sends_box("");
    let copy = *led.threads().last().expect("the copy");
    assert!(!before.contains(&copy));
    assert_eq!(led.app.room.card(copy).title, "Copy of Exporter");
    let sent = led.app.hand.heard.iter().find_map(|command| match command {
        Command::Prompt { thread, images, .. } if *thread == ThreadId(copy) => Some(images),
        _ => None,
    });
    let picture = &sent.expect("a message with a picture")[0];
    let name = picture.file_name().expect("a name").to_string_lossy();
    assert!(name.starts_with(&format!("{copy}-")), "{name}");
}

#[test]
fn an_agent_that_cannot_copy_or_has_not_begun_says_so() {
    let (mut led, exporter) = exporter();
    led.app.room.offers_forking(&super::super::AGENTS, false);
    let why = led.app.room.card(exporter).no_fork;
    assert!(why.is_some_and(|why| why.ends_with("cannot copy a conversation")));
    led.acts(BoardAct::Fork { thread: exporter });
    assert!(led.shown_box().is_none());

    led.app.room.offers_agents(&super::super::AGENTS);
    assert_eq!(led.app.room.card(exporter).no_fork, None);
    led.app.hand.holds_openings = true;
    let begun = working(&mut led, "Begun");
    let why = led.app.room.card(begun).no_fork;
    assert!(why.is_some_and(|why| why.contains("no conversation")));
    led.acts(BoardAct::Fork { thread: begun });
    assert!(led.shown_box().is_none());
}
