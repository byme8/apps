use serde_json::{Value, json};

use super::support::{ID, ended, heard, named, opened};
use crate::server::event::Event;
use crate::thread::Thread;
use crate::thread::message::{Message, Outgoing};
use crate::thread::opening::Picked;
use crate::thread::opening::held::Sent;
use crate::thread::opening::offer::Offer;

pub fn reply(text: &str) -> Value {
    json!({ "event": "text", "data": { "messageId": null, "text": text } })
}

pub fn command(id: &str, command: &str, output: &str, status: &str) -> Value {
    json!({ "event": "tool", "data": {
        "id": id,
        "title": command,
        "kind": "execute",
        "status": status,
        "input": [{ "kind": "command", "value": command }],
        "content": [{ "kind": "text", "value": output }],
    }})
}

pub fn sent(thread: &mut Thread, text: &str) -> Outgoing {
    let Some(Sent::Now(outgoing)) = thread.send(Message::plain(text)) else {
        panic!("the message was not sent");
    };
    thread.taken(outgoing.id);
    outgoing
}

pub fn said(thread: &mut Thread, text: &str, answer: &str) -> Outgoing {
    let outgoing = sent(thread, text);
    heard(thread, reply(answer));
    heard(
        thread,
        json!({ "event": "mark", "data": { "mark": outgoing.uuid } }),
    );
    heard(thread, ended("endTurn"));
    outgoing
}

pub fn talked(turns: &[(&str, &str)]) -> Thread {
    let mut thread = named(1);
    thread.belong_to("fake");
    for (text, answer) in turns {
        said(&mut thread, text, answer);
    }
    thread
}

pub fn switched(thread: &mut Thread, harness: &str) {
    thread.turn_to(harness, Picked::default(), Offer::default());
    assert!(thread.opening());
    thread.apply(opened(ID, &format!("{harness}-session")));
}

pub fn told(outgoing: &Outgoing) -> &str {
    let context = outgoing.context.as_ref().expect("a context");
    &context.text
}

pub fn small(thread: &mut Thread, request: u64, outcome: SmallOutcome) {
    thread.apply(Event::SmallAnswered {
        thread: ID,
        request,
        outcome,
    });
}

pub type SmallOutcome = Result<Value, crate::server::small::SmallFailure>;
