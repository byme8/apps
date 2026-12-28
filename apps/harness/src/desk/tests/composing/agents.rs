use super::support::{FIRST, failed, from_agent, prompts, queued, steers};
use crate::desk::tests::Room;
use crate::link::compose::message_box::BoxAct;
use crate::link::intent::Intent;
use crate::link::threads::Mark;
use crate::server::command::Command;
use crate::thread::message::Message;

const TEXT: &str = "start three threads";

fn waiting() -> Room {
    let (scratch, start) = queued(vec![from_agent(TEXT)]);
    Room::keeping(scratch, start)
}

fn asked(told: &[Command]) -> usize {
    let texts = prompts(told).into_iter().chain(steers(told));
    texts.filter(|text| text.contains(TEXT)).count()
}

fn steered(room: &mut Room) -> String {
    room.starts_turn("go");
    let key = room.key(0);
    room.acts(BoxAct::SteerNow { key });
    let told = room.to_agents();
    assert_eq!(asked(&told), 1);
    room.takes(&told);
    let uuid = told.iter().find_map(|command| match command {
        Command::Steer { uuid, .. } => Some(uuid.clone()),
        _ => None,
    });
    uuid.expect("a steered message")
}

#[test]
fn a_message_from_an_agent_names_it_and_cannot_be_edited() {
    let mut room = waiting();
    let queue = room.message_box().queue;
    let shown = &queue.messages[0];
    assert_eq!(
        shown.about.as_deref(),
        Some("From \u{201C}Thread 2\u{201D}")
    );
    assert!(!shown.can_edit);
    let why = "This goes out when you press Send next, or after your next message.";
    assert_eq!(queue.why.as_deref(), Some(why));
    let key = shown.key;
    room.acts(BoxAct::Edit { key });
    assert!(room.message_box().queue.editing.is_none());
}

#[test]
fn retry_does_not_repeat_an_agent_message_that_was_taken() {
    let mut room = waiting();
    room.acts(BoxAct::SendNext);
    room.opens(FIRST);
    let told = room.to_agents();
    assert_eq!(asked(&told), 1);
    room.takes(&told);
    room.hears(FIRST, failed(true));
    room.does(Intent::Retry { thread: FIRST });
    room.opens(FIRST);
    assert_eq!(asked(&room.to_agents()), 0);
    let why = "The agent may have got this before it broke off. Send next sends it again.";
    assert_eq!(room.message_box().queue.why.as_deref(), Some(why));

    room.acts(BoxAct::SendNext);
    assert_eq!(asked(&room.to_agents()), 1);
}

#[test]
fn retry_does_not_repeat_an_agent_message_that_was_steered() {
    let mut room = waiting();
    steered(&mut room);
    room.hears(FIRST, failed(true));
    room.does(Intent::Retry { thread: FIRST });
    room.opens(FIRST);
    assert_eq!(asked(&room.to_agents()), 0);
    room.acts(BoxAct::SendNext);
    assert_eq!(asked(&room.to_agents()), 1);
}

#[test]
fn a_steered_agent_message_that_was_read_leaves_the_queue_with_retry() {
    let mut room = waiting();
    let read = steered(&mut room);
    room.hears(FIRST, failed(true));
    room.does(Intent::Retry { thread: FIRST });
    room.opens_reading(Vec::new(), vec![read]);
    assert_eq!(asked(&room.to_agents()), 0);
    assert!(room.queued().is_empty());
}

#[test]
fn a_steered_agent_message_is_not_repeated_after_a_restart() {
    let mut room = waiting();
    let read = steered(&mut room);
    let mut room = room.quits();
    room.says("go on");
    room.opens_reading(Vec::new(), vec![read]);
    let told = room.to_agents();
    assert_eq!((prompts(&told).len(), asked(&told)), (1, 0));
    assert!(room.queued().is_empty());
}

#[test]
fn retry_sends_an_agent_message_that_was_not_taken() {
    let mut room = waiting();
    room.acts(BoxAct::SendNext);
    room.opens(FIRST);
    assert_eq!(asked(&room.to_agents()), 1);
    room.hears(FIRST, failed(false));
    room.does(Intent::Retry { thread: FIRST });
    assert_eq!(asked(&room.to_agents()), 1);
}

#[test]
fn a_thread_with_a_held_message_is_marked_open_or_not() {
    let (scratch, mut start) = queued(Vec::new());
    start.threads[1].unsent.queue = vec![Message::plain("not sent yet")];
    let mut room = Room::keeping(scratch, start);
    assert_eq!(room.mark(2), Mark::Held);
    room.goes_to(2);
    assert_eq!(room.mark(2), Mark::Held);
}
