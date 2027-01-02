use super::{Led, exporter};
use crate::desk::tests::board::WORKING;
use crate::desk::tests::board::tasks::led;
use crate::link::around::cited::{Cited, Citing};
use crate::link::intent::Intent;
use crate::thread::ThreadId;
use crate::thread::transcript::Content;

const QUESTION: &str = "Why a walrus?";

fn asks(led: &mut Led, thread: u64) -> u64 {
    let talk = led.app.room.talk_of(thread);
    let mut entries = talk.thread.transcript().entries().iter().rev();
    let entry = entries.find(|entry| match &entry.content {
        Content::Text(text) => text.text == "noted",
        _ => false,
    });
    let entry = entry.expect("the reply").key;
    let what = Cited::Reply {
        text: "noted".to_string(),
    };
    led.app.does(Intent::Fork(Citing {
        thread,
        entry,
        what,
        comment: QUESTION.to_string(),
    }));
    led.app.room.open().expect("the fork is open")
}

#[test]
fn ask_in_a_fork_of_a_thread_that_is_no_task_is_as_before() {
    let mut led = led(1, |_| {});
    led.writes(1, "the word is walrus");
    led.says(1, "noted");
    led.ends(1);
    let fork = asks(&mut led, 1);
    let record = led.record(fork);
    assert_eq!((record.parent, &record.task), (Some(ThreadId(1)), &None));
    assert_eq!(led.app.room.card_place(fork), WORKING);
    assert_eq!(led.app.room.card(fork).forked_from, None);
    let context = led.last_sent_to(fork).context;
    assert!(context.contains("Only answer the message that follows."));
    assert!(!context.contains("report"), "{context}");
}

#[test]
fn ask_in_a_fork_of_a_task_is_a_task_that_reports_for_itself() {
    let (mut led, exporter) = exporter();
    led.writes(exporter, "the word is walrus");
    led.says(exporter, "noted");
    led.finishes(exporter, "Large files export");
    let fork = asks(&mut led, exporter);
    assert_eq!(led.record(fork).parent, Some(ThreadId(exporter)));
    let card = led.app.room.card(fork);
    assert_eq!(card.forked_from.as_deref(), Some("Exporter"));
    let context = led.last_sent_to(fork).context;
    for part in ["Only answer the message", "report now speaks for it"] {
        assert!(context.contains(part), "{context}");
    }

    led.finishes(fork, "Because it is short");
    assert_eq!(led.line(fork), "Because it is short");
    assert_eq!(led.line(exporter), "Large files export");
}
