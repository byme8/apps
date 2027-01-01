use serde_json::{Value, json};

use crate::server::event::{ConfigOption, Event, NamedValue, Opened, OptionValue, ValueGroup};
use crate::thread::message::{Message, MessageId};
use crate::thread::opening::held::Sent;
use crate::thread::session::SessionState;
use crate::thread::transcript::kept::Kept;
use crate::thread::transcript::{Content, Speaker};
use crate::thread::{Outcome, Thread, ThreadId};

pub const ID: ThreadId = ThreadId(1);
const HARNESS: &str = "fake";

pub fn option(id: &str, value: &str, offered: &[&str]) -> ConfigOption {
    let values = offered
        .iter()
        .map(|name| NamedValue {
            value: (*name).to_string(),
            name: (*name).to_string(),
            description: None,
            efforts: None,
            lacks: Vec::new(),
        })
        .collect();
    ConfigOption {
        id: id.to_string(),
        name: id.to_string(),
        description: None,
        value: Some(OptionValue::Choice(value.to_string())),
        running: None,
        groups: vec![ValueGroup { name: None, values }],
    }
}

pub fn offered() -> Vec<ConfigOption> {
    vec![
        option("model", "fast", &["fast", "big"]),
        option("mode", "default", &["default", "plan", "bypass"]),
    ]
}

pub fn opened(thread: ThreadId, session: &str) -> Event {
    opened_with(thread, session, Vec::new())
}

pub fn opened_with(thread: ThreadId, session: &str, read: Vec<String>) -> Event {
    let opened = Opened {
        session: session.to_string(),
        options: offered(),
        mark: None,
        read,
    };
    Event::Opened { thread, opened }
}

pub fn resuming(id: u64) -> Thread {
    let session = SessionState {
        id: "session-1".to_string(),
        mark: Some("mark".to_string()),
        ..SessionState::default()
    };
    let mut thread = Thread::new(ThreadId(id));
    thread.belong_to(HARNESS);
    thread.show(Kept {
        sessions: [(HARNESS.to_string(), session)].into(),
        ..Kept::default()
    });
    assert!(thread.opening());
    assert!(
        thread
            .resuming()
            .is_some_and(|known| known.id == "session-1")
    );
    thread
}

pub fn named(id: u64) -> Thread {
    let mut thread = Thread::new(ThreadId(id));
    thread.address("Fake agent");
    thread.offer_steering(true);
    assert!(thread.opening());
    thread.apply(opened(ThreadId(id), "session-1"));
    thread
}

pub fn idle() -> Thread {
    named(1)
}

pub fn send(thread: &mut Thread, text: &str) -> MessageId {
    let Some(Sent::Now(outgoing)) = thread.send(Message::plain(text)) else {
        panic!("{text} was not sent");
    };
    thread.taken(outgoing.id);
    outgoing.id
}

pub fn working(text: &str) -> Thread {
    let mut thread = idle();
    send(&mut thread, text);
    thread
}

pub fn heard(thread: &mut Thread, update: Value) -> Vec<Outcome> {
    let update = serde_json::from_value(update).expect("an update in the server's shape");
    let thread_id = thread.id;
    thread.apply(Event::Update {
        thread: thread_id,
        update,
    })
}

pub fn ended(reason: &str) -> Value {
    json!({ "event": "turnEnded", "data": { "reason": reason } })
}

pub fn ended_unread(reason: &str, unread: &[u64], continues: bool) -> Value {
    let data = json!({ "reason": reason, "unread": unread, "continues": continues });
    json!({ "event": "turnEnded", "data": data })
}

pub fn failed(session_ended: bool, unread: Option<&[u64]>) -> Value {
    let mut data = json!({
        "kind": "agent",
        "message": "The model is overloaded.",
        "detail": "stderr text",
        "sessionEnded": session_ended,
    });
    if let Some(unread) = unread {
        data["unread"] = json!(unread);
    }
    json!({ "event": "failed", "data": data })
}

pub fn send_next(thread: &mut Thread) -> Option<String> {
    let message = thread.take_waiting()?;
    let text = message.text.clone();
    assert!(thread.send(message).is_some());
    Some(text)
}

pub fn places(thread: &Thread, text: &str) -> (usize, usize) {
    let said = thread
        .transcript()
        .entries()
        .iter()
        .filter(|entry| match &entry.content {
            Content::Text(said) => said.speaker == Speaker::User && said.text == text,
            _ => false,
        })
        .count();
    let queued = thread
        .queue()
        .messages()
        .filter(|message| message.text == text)
        .count();
    (said, queued)
}
