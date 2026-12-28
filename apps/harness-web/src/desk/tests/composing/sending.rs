use super::support::{FIRST, failed, prompts, steers};
use crate::desk::tests::Room;
use crate::desk::tests::support::{ended, saved};
use crate::link::compose::message_box::{BoxAct, Goes, SendMode};
use crate::link::intent::Intent;
use crate::store::tests::support::Scratch;
use crate::thread::message::SendMode as Kept;

fn steering() -> Room {
    let scratch = Scratch::new();
    let mut start = saved(&scratch, 2, Some(FIRST));
    start.send_mode.insert("fake".to_string(), Kept::Steer);
    Room::keeping(scratch, start)
}

#[test]
fn an_empty_message_is_not_sent() {
    let mut room = Room::with(1, Some(1));
    room.says("");
    room.says("  ");
    assert!(room.to_agents().is_empty());
    assert_eq!(room.sent(), [""; 0]);
}

#[test]
fn enter_in_a_turn_queues_until_the_turn_ends() {
    let mut room = Room::with(1, Some(1));
    room.starts_turn("one");
    assert_eq!(room.message_box().goes, Goes::Queue);
    room.says("two");
    assert_eq!(room.queued(), ["two"]);
    assert_eq!(room.composed().1, "");
    assert!(prompts(&room.to_agents()).is_empty());

    room.hears(1, ended());
    assert_eq!(prompts(&room.to_agents()), ["two"]);
    assert_eq!(room.queued(), [""; 0]);
}

#[test]
fn enter_in_a_turn_steers_when_the_harness_is_set_to_it() {
    let mut room = steering();
    room.starts_turn("one");
    assert_eq!(room.message_box().goes, Goes::Steer);
    room.says("two");
    let told = room.to_agents();
    assert_eq!(steers(&told), ["two"]);
    assert!(prompts(&told).is_empty());
    assert_eq!(room.composed().1, "");
}

#[test]
fn a_refused_prompt_is_back_in_the_box_with_its_picture() {
    let mut room = Room::with(1, Some(1));
    let picture = room.has_picture(1);
    room.says("Знайди помилку");
    assert!(room.images().is_empty());
    room.opens(1);
    assert_eq!(prompts(&room.to_agents()), ["Знайди помилку"]);
    room.hears(1, failed(false));

    assert_eq!(room.composed().1, "Знайди помилку");
    assert_eq!(room.images(), std::slice::from_ref(&picture.0));
    assert!(room.queued().is_empty());
    let room = room.quits();
    assert_eq!(room.composed().1, "Знайди помилку");
    assert_eq!(room.images(), [picture.0]);
}

#[test]
fn a_message_that_waits_for_the_agent_can_be_stopped_and_queued_behind() {
    let mut room = Room::with(1, Some(1));
    room.says("one");
    room.says("two");
    assert_eq!(
        (room.sent(), room.queued()),
        (vec!["one".into()], vec!["two".into()])
    );
    room.does(Intent::Quit);
    assert!(room.dialog().is_some());
    room.decides(crate::link::intent::Decision::Cancel);

    room.does(Intent::Stop { thread: 1 });
    assert_eq!(room.composed().1, "one");
    assert_eq!(room.sent(), [""; 0]);
    assert_eq!(room.queued(), ["two"]);
    assert!(room.message_box().queue.is_held);
    room.opens(1);
    assert!(prompts(&room.to_agents()).is_empty());
}

#[test]
fn a_message_that_was_waiting_at_the_end_is_back_above_the_unsent_text_once() {
    let mut room = Room::with(1, Some(1));
    room.says("ok");
    room.does(Intent::Typed(room.typed_in(1, "look into it")));
    let mut room = room.quits();
    for _ in 0..2 {
        assert_eq!(room.composed().1, "ok\nlook into it");
        assert_eq!(room.sent(), [""; 0]);
        assert!(room.to_agents().is_empty());
        room = room.quits();
    }
}

#[test]
fn a_waiting_message_that_is_sent_again_at_once_after_a_crash_is_not_doubled() {
    let mut room = Room::with(1, Some(1));
    room.says("ok");
    let mut room = {
        room.desk.save_now(crate::thread::ThreadId(1));
        room.restart()
    };
    let text = room.composed().1;
    assert_eq!(text, "ok");
    room.says(&text);
    assert_eq!(room.sent(), ["ok"]);
    assert_eq!(room.composed().1, "");
}

#[test]
fn the_send_mode_of_one_thread_holds_in_every_open_thread() {
    let mut room = Room::with(2, Some(1));
    room.starts_turn("one");
    room.goes_to(2);
    room.starts_turn("two");
    assert_eq!(room.message_box().goes, Goes::Queue);
    room.goes_to(1);
    room.acts(BoxAct::PickSendMode {
        mode: SendMode::Steer,
    });
    assert_eq!(room.message_box().goes, Goes::Steer);
    room.goes_to(2);
    room.says("more");
    assert_eq!(steers(&room.to_agents()), ["more"]);

    let room = room.quits();
    assert_eq!(room.message_box().send_mode, Some(SendMode::Steer));
}
