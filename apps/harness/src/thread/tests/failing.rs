use serde_json::json;

use super::support::{failed, heard, idle, named, opened, resuming, send, working};
use crate::server::event::{Event, Failure};
use crate::thread::state::{Problem, Retry, State};
use crate::thread::{Thread, ThreadId};

fn lost() -> Failure {
    Failure {
        message: "The agent server has stopped.".to_string(),
        stderr: "server stderr".to_string(),
    }
}

fn disconnected() -> State {
    State::Failed(Problem::Disconnected(lost()))
}

fn asking(thread: &mut Thread) {
    let tool = json!({ "id": "tool-1", "title": "Run it", "kind": "execute", "status": "pending" });
    let choices = json!([{ "id": "allow", "name": "Yes", "allows": true }]);
    let data = json!({ "request": 1, "tool": tool, "choices": choices });
    heard(thread, json!({ "event": "permission", "data": data }));
}

#[test]
fn an_agent_whose_session_dies_fails_only_its_thread_with_the_reason() {
    // TEST_POINT: R19, one agent process dying must not touch the other threads
    let mut dying = working("go");
    let mut other = named(2);
    send(&mut other, "go");
    let event = |thread: ThreadId| Event::Update {
        thread,
        update: serde_json::from_value(failed(true, None)).expect("a failure"),
    };

    dying.apply(event(dying.id));
    other.apply(event(dying.id));

    match dying.state() {
        State::Failed(Problem::Agent(failure)) => {
            assert_eq!(failure.message, "The model is overloaded.");
            assert_eq!(failure.stderr, "stderr text");
        }
        state => panic!("expected the agent's failure, got {state:?}"),
    }
    assert_eq!(other.state(), &State::Working);
}

#[test]
fn the_end_of_the_server_fails_every_thread_that_was_open() {
    // TEST_POINT: R19, when the server dies every thread that is not Closed becomes Failed
    let mut loading = Thread::new(ThreadId(5));
    assert!(loading.opening());
    let mut waiting = working("go");
    asking(&mut waiting);
    assert_eq!(waiting.state(), &State::Waiting);
    let mut threads = [idle(), working("go"), waiting, loading];
    let mut closed = Thread::new(ThreadId(6));

    for thread in &mut threads {
        thread.apply(Event::Closed { reason: lost() });
    }
    closed.apply(Event::Closed { reason: lost() });

    for thread in &threads {
        assert_eq!(thread.state(), &disconnected());
    }
    assert_eq!(closed.state(), &State::Closed);
}

#[test]
fn retry_brings_a_thread_back_after_the_server_died() {
    // TEST_POINT: R19, Retry starts the server again and the thread resumes its session
    let mut thread = working("go");
    thread.apply(Event::Closed { reason: lost() });
    assert_eq!(thread.retry(), Some(Retry::Connect));
    assert_eq!(thread.state(), &State::Loading);
    assert!(
        thread
            .resuming()
            .is_some_and(|known| known.id == "session-1")
    );

    thread.apply(opened(thread.id, "session-1"));

    assert_eq!(thread.state(), &State::Idle);
    assert!(thread.takes_message());
}

#[test]
fn retry_after_a_failure_that_left_the_session_alive_goes_on_without_opening() {
    // TEST_POINT: R19, a failure of one turn is recovered in place, with no new session
    let mut thread = working("go");
    heard(&mut thread, failed(false, None));

    assert_eq!(thread.retry(), Some(Retry::GoOn));
    assert_eq!(thread.state(), &State::Idle);
}

#[test]
fn a_failed_thread_whose_session_is_gone_cannot_retry() {
    // TEST_POINT: R19, a conversation the agent no longer has offers Remove only
    let mut thread = resuming(7);
    let gone = json!({
        "event": "failed",
        "data": { "kind": "gone", "message": "", "detail": "", "sessionEnded": true },
    });
    heard(&mut thread, gone);

    assert_eq!(thread.state(), &State::Failed(Problem::Gone(String::new())));
    assert_eq!(thread.retry(), None);
}
