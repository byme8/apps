use super::support::{failed, prompts, queued, steers};
use crate::desk::tests::Room;
use crate::desk::tests::support::ended;
use crate::link::compose::message_box::BoxAct;
use crate::link::intent::Intent;
use crate::store::tests::support::png;
use crate::thread::message::Message;

const HELD: &str = "Nothing is sent until you press Send next.";

fn at_work(messages: &[&str]) -> Room {
    let mut room = Room::with(2, Some(1));
    room.starts_turn("go");
    for message in messages {
        room.says(message);
    }
    room.to_agents();
    room
}

fn cancelled() -> serde_json::Value {
    serde_json::json!({ "event": "turnEnded", "data": { "reason": "cancelled" } })
}

#[test]
fn after_stop_an_edit_a_removal_and_a_restart_the_rest_is_held_in_order() {
    let mut room = at_work(&["one", "two", "three"]);
    room.does(Intent::Stop { thread: 1 });
    room.hears(1, cancelled());
    let queue = room.message_box().queue;
    assert!(queue.is_held && queue.can_send_next);
    assert_eq!(queue.why.as_deref(), Some(HELD));

    let (first, second) = (room.key(0), room.key(1));
    room.acts(BoxAct::Edit { key: second });
    let text = "two, better".to_string();
    room.acts(BoxAct::KeepEdit { key: second, text });
    room.acts(BoxAct::RemoveWaiting { key: first });

    let mut room = room.quits();
    assert_eq!(room.queued(), ["two, better", "three"]);
    assert!(room.message_box().queue.is_held);
    assert!(room.to_agents().is_empty());

    room.acts(BoxAct::SendNext);
    room.opens(1);
    let told = room.to_agents();
    assert_eq!(prompts(&told), ["two, better"]);
    room.takes(&told);
    room.hears(1, ended());
    assert_eq!(prompts(&room.to_agents()), ["three"]);
}

#[test]
fn a_failed_turn_holds_the_queue() {
    let mut room = at_work(&["one"]);
    room.hears(1, failed(false));
    assert!(room.message_box().queue.is_held);
    assert!(prompts(&room.to_agents()).is_empty());
}

#[test]
fn what_was_steered_and_not_read_is_first_after_a_restart() {
    let mut room = at_work(&["one", "two"]);
    let key = room.key(1);
    room.acts(BoxAct::SteerNow { key });
    assert_eq!(steers(&room.to_agents()), ["two"]);
    assert_eq!(room.queued(), ["one"]);

    let room = room.quits();
    assert_eq!(room.queued(), ["two", "one"]);
    assert!(room.message_box().queue.is_held);
}

#[test]
fn an_act_finds_its_message_after_the_one_before_it_has_left() {
    let mut room = at_work(&["one", "two", "three"]);
    let (first, second) = (room.key(0), room.key(1));
    room.hears(1, ended());
    assert_eq!(prompts(&room.to_agents()), ["one"]);
    room.acts(BoxAct::RemoveWaiting { key: second });
    room.acts(BoxAct::RemoveWaiting { key: first });
    assert_eq!(room.queued(), ["three"]);
}

#[test]
fn a_message_is_not_sent_while_it_is_edited_and_a_second_edit_waits() {
    let mut room = at_work(&["one", "two"]);
    let (first, second) = (room.key(0), room.key(1));
    room.acts(BoxAct::Edit { key: first });
    let text = "one, half".to_string();
    room.acts(BoxAct::TypeEdit { key: first, text });
    room.acts(BoxAct::Edit { key: second });
    room.acts(BoxAct::SteerNow { key: first });
    room.hears(1, ended());
    assert!(room.to_agents().is_empty());
    let editing = room.message_box().queue.editing.expect("an edit");
    assert_eq!((editing.key, &*editing.text), (first, "one, half"));

    let text = "one, whole".to_string();
    room.acts(BoxAct::KeepEdit { key: first, text });
    assert_eq!(prompts(&room.to_agents()), ["one, whole"]);
}

#[test]
fn an_edit_is_kept_over_a_switch_and_a_quit_and_escape_gives_the_first_text() {
    let mut room = at_work(&["one"]);
    let key = room.key(0);
    room.acts(BoxAct::Edit { key });
    let text = "one, half".to_string();
    room.acts(BoxAct::TypeEdit { key, text });
    room.goes_to(2);
    room.goes_to(1);
    let editing = room.message_box().queue.editing.expect("an edit");
    assert_eq!((editing.key, &*editing.text), (key, "one, half"));

    room.acts(BoxAct::RestoreEdit { key });
    assert_eq!(room.queued(), ["one"]);
    let text = "one, again".to_string();
    room.acts(BoxAct::Edit { key });
    room.acts(BoxAct::TypeEdit { key, text });
    assert_eq!(room.quits().queued(), ["one, again"]);
}

#[test]
fn an_emptied_message_is_removed_and_a_removed_one_takes_its_picture_along() {
    let mut room = at_work(&["one"]);
    let key = room.key(0);
    room.acts(BoxAct::Edit { key });
    let text = "  ".to_string();
    room.acts(BoxAct::KeepEdit { key, text });
    assert!(room.queued().is_empty());

    let picture = room.has_picture(1);
    room.says("look");
    let shown = room.message_box().queue.messages.remove(0);
    assert_eq!(shown.about.as_deref(), Some("1 image"));
    room.acts(BoxAct::RemoveWaiting { key: shown.key });
    assert!(room.desk.store.conversations().flush(super::LONGEST_WAIT));
    assert!(!room.image_file(&picture.0).exists());
}

#[test]
fn a_long_message_is_shown_cut_and_edited_whole() {
    let long = "ї".repeat(900);
    let (scratch, start) = queued(vec![Message::plain(&long)]);
    let mut room = Room::keeping(scratch, start);
    assert_eq!(room.queued()[0].chars().count(), 400);
    let key = room.key(0);
    room.acts(BoxAct::Edit { key });
    let editing = room.message_box().queue.editing;
    assert_eq!(editing.map(|editing| editing.text), Some(long));
}

#[test]
fn a_refused_steer_is_back_in_front_and_held() {
    let mut room = at_work(&["one"]);
    let key = room.key(0);
    room.acts(BoxAct::SteerNow { key });
    let told = room.to_agents();
    let [crate::server::command::Command::Steer { message, .. }] = told[..] else {
        panic!("one steered message");
    };
    room.desk.route(crate::server::event::Event::SteerRefused {
        thread: crate::thread::ThreadId(1),
        message,
        problem: Some("The turn is over.".to_string()),
    });
    room.pump();
    assert_eq!(room.queued(), ["one"]);
    assert!(room.message_box().queue.is_held);
    let said = room.said_by(1);
    let why = "The message was not steered: The turn is over.";
    assert_eq!(said.last().map(String::as_str), Some(why));
}

#[test]
fn pictures_in_the_queue_are_kept_over_a_restart() {
    let mut room = at_work(&[]);
    room.announces(1);
    room.uploads(1, png());
    room.adds();
    let picture = room.images();
    room.says("");
    let room = room.quits();
    let queue = &room.record(1).expect("the thread").unsent.queue;
    assert_eq!(queue[0].images[0].0, picture[0]);
    assert!(room.image_file(&picture[0]).exists());
}
