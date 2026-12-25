use serde_json::{Value, json};

use super::carrying::{reply, said, small, switched, talked, told};
use super::support::{ended, heard};
use crate::server::small::SmallFailure;
use crate::thread::Thread;
use crate::thread::context::LIMIT;
use crate::thread::message::{Message, Outgoing};
use crate::thread::opening::held::Sent;
use crate::thread::topics::SmallRequest;

const ROOM: usize = 240_000;
const OPENING: &str = "the opening message of the matter";
const ASKED: &str = "go";

fn long(harness: &str) -> Thread {
    let filler = "a".repeat(2_000);
    let mut thread = talked(&[("older matter", "noted")]);
    said(&mut thread, OPENING, &filler);
    for at in 0..40 {
        said(&mut thread, &format!("step {at}"), &filler);
    }
    said(&mut thread, "the newest question", "the newest reply");
    switched(&mut thread, harness);
    thread.offer_small(Some(ROOM));
    thread
}

fn asked(sent: Option<Sent>) -> SmallRequest {
    match sent {
        Some(Sent::Ask(request)) => request,
        _ => panic!("the small model was not asked"),
    }
}

fn left(sent: Option<Sent>) -> Outgoing {
    match sent {
        Some(Sent::Now(outgoing)) => outgoing,
        _ => panic!("the message did not leave"),
    }
}

fn topic(number: u32, title: &str, text: &str) -> Value {
    json!({
        "number": number,
        "title": title,
        "mention": format!("{title} ended well."),
        "isFinished": true,
        "buildsOn": [],
        "text": text,
    })
}

fn positions(thread: &Thread) -> Vec<u64> {
    let entries = thread.transcript().entries();
    entries.iter().map(|entry| entry.key).collect()
}

fn two_matters(thread: &Thread) -> Value {
    let positions = positions(thread);
    json!({
        "segments": [{ "from": positions[0], "topic": 1 }, { "from": positions[2], "topic": 2 }],
        "topics": [topic(1, "Older", "old text"), topic(2, "Current", "current text")],
    })
}

#[test]
fn a_conversation_below_the_limit_makes_no_request() {
    // TEST_POINT: R7, a short conversation is sent word for word and costs no small model
    let mut thread = talked(&[("short", "reply")]);
    switched(&mut thread, "second");
    thread.offer_small(Some(ROOM));

    let outgoing = left(thread.send(Message::plain(ASKED)));

    assert!(told(&outgoing).contains("short"));
    assert!(thread.preparing().is_none());
}

#[test]
fn a_long_conversation_arrives_compacted_with_every_topic_named() {
    // TEST_POINT: R7, the last topic word for word, every other one named, below the limit
    let mut thread = long("second");
    let request = asked(thread.send(Message::plain(ASKED)));
    assert!(thread.is_held() && thread.preparing().is_some());
    let answer = two_matters(&thread);

    small(&mut thread, request.number, Ok(answer));
    let outgoing = left(thread.release());

    let text = told(&outgoing);
    assert!(text.chars().count() <= LIMIT);
    assert!(text.contains("the newest question") && text.contains("the newest reply"));
    assert!(text.contains("- Older (positions 1 to 2): Older ended well."));
    assert!(text.contains("Topic now: Current"));
}

#[test]
fn one_single_matter_gives_one_topic_with_its_opening_message() {
    // TEST_POINT: stage 07, the message that opened the matter arrives word for word
    let mut thread = long("second");
    let request = asked(thread.send(Message::plain(ASKED)));
    let first = positions(&thread)[0];
    let answer = json!({
        "segments": [{ "from": first, "topic": 1 }],
        "topics": [topic(1, "One matter", "all of it")],
    });

    small(&mut thread, request.number, Ok(answer));
    let outgoing = left(thread.release());

    let context = outgoing.context.expect("a context");
    assert_eq!(context.told.len(), 1);
    assert!(context.text.contains("User:\nolder matter"));
}

#[test]
fn found_topics_are_used_again_and_only_the_newer_entries_are_read() {
    // TEST_POINT: R20, a second lost session does not pay for the same entries twice
    let mut thread = long("second");
    let request = asked(thread.send(Message::plain(ASKED)));
    let answer = two_matters(&thread);
    small(&mut thread, request.number, Ok(answer));
    let outgoing = left(thread.release());
    thread.taken(outgoing.id);
    heard(&mut thread, reply("answered"));
    heard(&mut thread, ended("endTurn"));
    switched(&mut thread, "third");
    thread.offer_small(Some(ROOM));

    let again = asked(thread.send(Message::plain("once more")));

    assert!(again.text.contains("<topics_so_far>") && again.text.contains("current text"));
    assert!(again.text.contains("answered"));
    assert!(!again.text.contains(OPENING) && !again.text.contains("step 3"));
}

#[test]
fn a_clear_drops_the_stored_topics() {
    // TEST_POINT: R20, a topic never covers anything from before the last break
    let mut thread = long("second");
    let request = asked(thread.send(Message::plain(ASKED)));
    let answer = two_matters(&thread);
    small(&mut thread, request.number, Ok(answer));
    let outgoing = left(thread.release());
    thread.taken(outgoing.id);
    let (_, _, change) = thread.collect();
    assert_eq!(change.list.expect("new topics").len(), 2);

    heard(
        &mut thread,
        json!({ "event": "session", "data": { "session": "cleared" } }),
    );

    let (_, _, change) = thread.collect();
    assert!(change.list.expect("dropped topics").is_empty());
}

#[test]
fn a_small_model_that_fails_does_not_hold_the_message_back() {
    // TEST_POINT: R20, a failure, a wrong form and the usage limit still send the message
    let wrong = json!({ "segments": [{ "from": 0, "topic": 1 }], "topics": [] });
    let failures = [
        (Err(SmallFailure::Other("broke".into())), "broke"),
        (Ok(wrong), "made no sense"),
        (Err(SmallFailure::Limit), "the usage limit is reached"),
    ];
    for (outcome, why) in failures {
        let mut thread = long("second");
        let request = asked(thread.send(Message::plain(ASKED)));

        small(&mut thread, request.number, outcome);
        let outgoing = left(thread.release());

        let context = outgoing.context.expect("a context");
        assert!(context.text.contains("older matter"), "{why}");
        assert!(context.text.contains("the newest reply"), "{why}");
        assert!(context.text.contains("[Left out: "), "{why}");
        assert!(context.note("Second").contains(why), "{why}");
    }
}

#[test]
fn stopping_the_compaction_gives_the_message_back() {
    // TEST_POINT: R12 and R19, Stop works while the topics are found, and a late answer is ignored
    let mut thread = long("second");
    let request = asked(thread.send(Message::plain(ASKED)));

    let back = thread.give_up_held().expect("the message");

    assert_eq!(back.text, ASKED);
    let answer = two_matters(&thread);
    small(&mut thread, request.number, Ok(answer));
    assert!(thread.release().is_none());
    assert!(!thread.is_busy() && thread.takes_message());
}
