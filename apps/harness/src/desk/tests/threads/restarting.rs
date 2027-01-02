use crate::desk::Note;
use crate::desk::tests::Room;
use crate::desk::tests::fixture::failed;
use crate::desk::tests::support::{asks_permission, ended, said, saved};
use crate::link::intent::{Choice, Intent, PickedAnswer, Walk};
use crate::link::standing::Ask;
use crate::link::threads::Mark;
use crate::list::model::Mark as Now;
use crate::server::command::Command;
use crate::store::tests::support::Scratch;
use crate::thread::ThreadId;

#[test]
fn the_active_thread_is_open_after_a_restart_with_its_text() {
    let mut room = Room::with(3, Some(1));
    room.goes_to(2);
    room.does(Intent::Typed(room.typed_in(2, "not yet")));
    room.does(Intent::Quit);
    let mut room = room.restart();
    assert_eq!(room.open(), Some(2));
    assert_eq!(room.composed().1, "not yet");
    assert!(room.to_agents().is_empty());
    room.does(Intent::Walk { to: Walk::Earlier });
    assert_eq!(room.open(), Some(2));
}

fn starts(told: &[Command]) -> usize {
    let is_start =
        |told: &&Command| matches!(told, Command::Create { .. } | Command::Resume { .. });
    told.iter().filter(is_start).count()
}

#[test]
fn after_a_restart_a_click_shows_the_conversation_and_the_first_key_starts_one_agent() {
    let mut room = Room::with(2, Some(1));
    room.starts_turn("go");
    room.hears(1, said("Done."));
    room.hears(1, ended());
    room.goes_to(2);
    room.does(Intent::Quit);
    let mut room = room.restart();

    room.goes_to(1);
    assert_eq!(room.said_by(1), ["go", "Done."]);
    assert_eq!(starts(&room.to_agents()), 0);

    room.does(Intent::Typed(room.typed_in(1, "o")));
    let told = room.to_agents();
    assert!(matches!(&told[..], [Command::Resume { thread, .. }] if thread.0 == 1));
    for text in ["on", "on w"] {
        room.does(Intent::Typed(room.typed_in(1, text)));
    }
    room.opens(1);
    room.does(Intent::Typed(room.typed_in(1, "on we")));
    assert_eq!(starts(&room.to_agents()), 0);
}

#[test]
fn a_failed_thread_is_marked_after_a_restart_also_when_it_is_opened() {
    // TEST_POINT: the mark is the same before the conversation is loaded and after
    let mut room = Room::with(2, Some(1));
    room.starts_turn("go");
    room.hears(1, failed("The model is overloaded.", true));
    assert_eq!(room.mark(1), Mark::Failed);
    room.goes_to(2);
    room.does(Intent::Quit);
    let mut room = room.restart();

    assert!(!room.desk.talks.contains_key(&ThreadId(1)));
    assert_eq!((room.mark(1), room.mark(2)), (Mark::Failed, Mark::None));
    assert_eq!(room.desk.mark_now(ThreadId(1)), Now::Failed);
    room.goes_to(1);
    assert!(room.desk.talks.contains_key(&ThreadId(1)));
    assert_eq!(room.mark(1), Mark::Failed);
    assert_eq!(room.desk.mark_now(ThreadId(1)), Now::Failed);
}

#[test]
fn nothing_is_open_when_nothing_was() {
    let room = Room::with(2, None);
    assert_eq!(room.open(), None);
    assert!(
        room.desk
            .window(crate::desk::tests::MAIN)
            .is_some_and(|w| w.head.is_none())
    );
}

#[test]
fn a_thread_out_of_view_works_on_and_shows_that_it_has_finished() {
    let mut room = Room::with(2, Some(1));
    room.starts_turn("go");
    room.goes_to(2);
    room.hears(1, said("Done."));
    assert_eq!(room.mark(1), Mark::Working);
    room.hears(1, ended());
    assert_eq!(room.mark(1), Mark::Finished);
    room.goes_to(1);
    assert_eq!(room.mark(1), Mark::None);
    assert_eq!(room.said_by(1), ["go", "Done."]);
}

#[test]
fn a_turn_that_ends_in_an_inactive_window_is_seen_when_it_comes_back() {
    let mut room = Room::with(1, Some(1));
    room.starts_turn("go");
    let window = crate::desk::tests::MAIN;
    let is_active = false;
    room.note(Note::Active { window, is_active });
    room.hears(1, ended());
    assert_eq!(room.mark(1), Mark::Finished);
    let is_active = true;
    room.note(Note::Active { window, is_active });
    assert_eq!(room.mark(1), Mark::None);
}

#[test]
fn an_answer_sent_just_before_a_switch_reaches_its_own_thread() {
    let mut room = Room::with(2, Some(1));
    room.starts_turn("one");
    room.hears(1, asks_permission(7));
    room.goes_to(2);
    room.starts_turn("two");
    room.hears(2, asks_permission(7));
    assert_eq!((room.mark(1), room.mark(2)), (Mark::Waiting, Mark::Waiting));
    room.to_agents();
    room.does(Intent::Answer {
        thread: 1,
        request: 7,
        choice: "yes".to_string(),
    });
    let told = room.to_agents();
    assert!(matches!(told[..], [Command::Answer { thread, .. }] if thread.0 == 1));
    assert_eq!(room.mark(2), Mark::Waiting);
}

#[test]
fn a_half_answered_question_is_as_it_was_left() {
    let mut room = Room::with(2, Some(1));
    room.starts_turn("go");
    room.is_asked();
    let (thread, request) = (1, crate::desk::tests::asking::REQUEST);
    room.does(Intent::Pick(PickedAnswer {
        thread,
        request,
        question: 1,
        choice: Choice::Offered { at: 1 },
    }));
    room.goes_to(2);
    room.goes_to(1);
    let Some(Ask::Questions { questions, .. }) = room.ask() else {
        panic!("the question");
    };
    assert_eq!(questions[1].picked, [1]);
}

#[test]
fn walking_goes_round_the_list_and_back_to_the_one_before() {
    let scratch = Scratch::new();
    let mut threads = saved(&scratch, 3, Some(1));
    threads.threads[1].harness = "gone".to_string();
    let mut room = Room::keeping(scratch, threads);
    let mut walks = |to| {
        room.does(Intent::Walk { to });
        room.thread()
    };
    assert_eq!(walks(Walk::Next), 3);
    assert_eq!(walks(Walk::Next), 1);
    assert_eq!(walks(Walk::Previous), 3);
    assert_eq!(walks(Walk::Earlier), 1);
    assert_eq!(walks(Walk::Earlier), 3);
}

#[test]
fn a_thread_of_an_agent_that_is_not_known_says_so() {
    let scratch = Scratch::new();
    let mut threads = saved(&scratch, 1, Some(1));
    threads.threads[0].harness = "gone".to_string();
    let room = Room::keeping(scratch, threads);
    let window = room
        .desk
        .window(crate::desk::tests::MAIN)
        .expect("the window");
    let head = window.head.as_ref().expect("a head");
    assert_eq!(head.unknown_agent.as_deref(), Some("gone"));
}
