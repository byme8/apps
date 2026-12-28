use super::support::{
    ID, ended, ended_unread, failed, heard, idle, places, send, send_next, working,
};
use crate::server::event::{Event, Failure};
use crate::thread::message::{Message, SendMode};
use crate::thread::state::{Problem, State};
use crate::thread::{Outcome, Thread};

fn steered(thread: &mut Thread, text: &str) -> crate::thread::message::MessageId {
    let steered = thread.steer(Message::plain(text));
    let id = steered.expect("a message that is steered").id;
    thread.taken(id);
    id
}

fn queued(thread: &Thread) -> Vec<String> {
    thread.queue().messages().map(|m| m.text.clone()).collect()
}

#[test]
fn a_steered_message_the_agent_read_stays_in_the_conversation_only() {
    // TEST_POINT: D20, a steered message the agent read is never given back to the queue
    let mut thread = working("go");
    steered(&mut thread, "be brief");
    assert_eq!(thread.unsettled().count(), 1);

    heard(&mut thread, ended_unread("endTurn", &[], false));

    assert_eq!(places(&thread, "be brief"), (1, 0));
    assert_eq!(thread.unsettled().count(), 0);
    assert_eq!(thread.state(), &State::Idle);
}

#[test]
fn stop_gives_back_exactly_the_unread_steered_messages_at_the_front_held() {
    // TEST_POINT: R16, a message steered just before Stop is in the queue if the agent did not read it
    let mut thread = working("go");
    thread.queue_mut().push(Message::plain("queued"));
    let read = steered(&mut thread, "read one");
    let unread_a = steered(&mut thread, "unread a");
    let unread_b = steered(&mut thread, "unread b");
    assert!(thread.stop());

    heard(
        &mut thread,
        ended_unread("cancelled", &[unread_a.0, unread_b.0], false),
    );

    assert!(read.0 < unread_a.0);
    assert_eq!(places(&thread, "read one"), (1, 0));
    assert_eq!(places(&thread, "unread a"), (0, 1));
    assert_eq!(places(&thread, "unread b"), (0, 1));
    assert_eq!(queued(&thread), ["unread a", "unread b", "queued"]);
    assert!(thread.queue().is_held());
    assert_eq!(thread.unsettled().count(), 0);
}

#[test]
fn a_failed_turn_gives_back_the_messages_it_names_and_holds_the_queue() {
    // TEST_POINT: R16, after a failure the unread messages go to the front of the queue, held
    let mut thread = working("go");
    let unread = steered(&mut thread, "not read");
    let read = steered(&mut thread, "read");

    heard(&mut thread, failed(false, Some(&[unread.0])));

    assert!(read.0 > unread.0);
    assert_eq!(places(&thread, "not read"), (0, 1));
    assert_eq!(places(&thread, "read"), (1, 0));
    assert!(thread.queue().is_held());
    assert!(matches!(thread.state(), State::Failed(Problem::Agent(_))));
}

#[test]
fn a_refused_steer_goes_to_the_front_of_the_queue_and_never_stays_in_the_conversation() {
    // TEST_POINT: R16, noTurn puts the message at the front of the queue, another refusal also holds
    let mut thread = working("go");
    let id = steered(&mut thread, "too late");
    let refused = Event::SteerRefused {
        thread: ID,
        message: id,
        problem: None,
    };
    thread.apply(refused);

    assert_eq!(places(&thread, "too late"), (0, 1));
    assert!(!thread.queue().is_held());

    let other = steered(&mut thread, "refused");
    let problem = Some("The agent does not take it.".to_string());
    thread.apply(Event::SteerRefused {
        thread: ID,
        message: other,
        problem,
    });

    assert_eq!(places(&thread, "refused"), (0, 1));
    assert!(thread.queue().is_held());
}

#[test]
fn a_lost_connection_gives_back_the_sent_prompt_and_the_steered_messages() {
    // TEST_POINT: R16 and R19, nothing typed is lost when the server dies mid turn
    let mut thread = working("the prompt");
    steered(&mut thread, "steered");
    let reason = Failure {
        message: "The agent server has stopped.".into(),
        stderr: String::new(),
    };

    let outcomes = thread.apply(Event::Closed { reason });

    assert_eq!(places(&thread, "steered"), (0, 1));
    let given_back = outcomes.iter().any(|outcome| match outcome {
        Outcome::GiveBack(message) => message.text == "the prompt",
        _ => false,
    });
    assert!(given_back);
}

#[test]
fn a_turn_that_continues_keeps_the_unread_message_in_the_conversation_once() {
    // TEST_POINT: R16, a steer sent as the turn ends is in the transcript or the queue, never both
    let mut thread = working("go");
    let late = steered(&mut thread, "later please");

    heard(&mut thread, ended_unread("endTurn", &[late.0], true));
    assert!(thread.in_turn());
    assert_eq!(places(&thread, "later please"), (1, 0));

    heard(&mut thread, ended("endTurn"));
    assert_eq!(places(&thread, "later please"), (1, 0));
    assert_eq!(thread.state(), &State::Idle);
}

#[test]
fn a_turn_that_ends_with_an_unread_message_gives_it_back_to_the_queue() {
    // TEST_POINT: R16, a message the agent dropped is not lost when the turn ends normally
    let mut thread = working("go");
    let dropped = steered(&mut thread, "dropped");

    heard(&mut thread, ended_unread("endTurn", &[dropped.0], false));

    assert_eq!(places(&thread, "dropped"), (0, 1));
    assert!(thread.queue().is_held());
    assert!(send_next(&mut thread).is_none());
}

#[test]
fn steering_is_offered_only_where_the_agent_has_it_and_a_turn_is_running() {
    // TEST_POINT: R15, Steer is offered only for an agent that advertises it, and only mid turn
    let mut thread = idle();
    thread.set_send_mode(SendMode::Steer);
    assert_eq!(thread.send_mode(), SendMode::Steer);
    assert_eq!(thread.mode_now(), SendMode::Queue);

    send(&mut thread, "go");
    assert_eq!(thread.mode_now(), SendMode::Steer);
    assert!(thread.stop());
    assert_eq!(thread.mode_now(), SendMode::Queue);

    let mut without = working("go");
    without.set_send_mode(SendMode::Steer);
    without.offer_steering(false);
    assert!(!without.offers_steering());
    assert_eq!(without.mode_now(), SendMode::Queue);
    assert!(without.steer(Message::plain("no")).is_none());
}

#[test]
fn the_send_mode_starts_as_queue() {
    // TEST_POINT: R15, nothing is steered until the user chooses it
    assert_eq!(idle().send_mode(), SendMode::Queue);
}
