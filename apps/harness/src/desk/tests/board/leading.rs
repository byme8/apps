use super::{BoardAct, Room, said_anew};
use crate::desk::tests::MAIN;
use crate::desk::tests::composing::{failed, prompts};
use crate::desk::tests::support::{asks_permission, ended};
use crate::desk::timers::Purpose;
use crate::link::around::board::{BoardColumn, BoardLabel, BoardPlace, Leading};
use crate::link::compose::message_box::BoxAct;
use crate::link::compose::new_task::NewTask;
use crate::link::intent::Intent;
use crate::store::tests::support::png;
use crate::thread::ThreadId;

const OPEN: BoardAct = BoardAct::NewTask { is_shown: true };
const CLOSE: BoardAct = BoardAct::NewTask { is_shown: false };

impl Room {
    fn new_task(&self) -> Option<NewTask> {
        let window = self.desk.window(MAIN).expect("the main window");
        self.desk.composing_of(window).new_task
    }

    fn led_by(&mut self) -> Leading {
        self.cards();
        let board = self.desk.board_of_apparatus(None);
        board.leading.expect("the main agent")
    }
}

#[test]
fn a_task_is_given_from_inside_another_thread_without_touching_it() {
    let mut room = Room::with_board(2, None);
    let main = room.main_thread();
    room.goes_to(1);
    room.does(Intent::Typed(room.typed_in(1, "for later")));
    room.at_board(OPEN);
    let opened = room.new_task().expect("the box");
    assert_eq!((opened.thread, &*opened.composed.text), (main, ""));

    room.does(Intent::Send(room.typed_in(main, "Icons are blurry")));
    room.at_board(CLOSE);
    room.opens(main);
    let sent = prompts(&room.to_agents());
    assert_eq!(sent.len(), 1);
    assert!(sent[0].ends_with("Icons are blurry"), "{sent:?}");
    assert_eq!(room.open(), Some(1));
    assert_eq!(room.unsent(), "for later");
    assert!(room.new_task().is_none());
    assert_eq!(room.led_by().written, "Icons are blurry");
}

#[test]
fn text_that_was_closed_is_in_the_main_thread_also_after_a_restart() {
    let mut room = Room::with_board(1, None);
    let main = room.main_thread();
    room.at_board(OPEN);
    room.does(Intent::Typed(room.typed_in(main, "half a thought")));
    room.at_board(CLOSE);
    assert_eq!(room.kept_text(main), "half a thought");

    let mut room = room.restart();
    room.offers_agents(&[("fake", true)]);
    room.at_board(OPEN);
    let opened = room.new_task().expect("the box");
    assert_eq!(opened.composed.text, "half a thought");
}

#[test]
fn a_picture_added_in_the_box_arrives_in_the_main_thread() {
    let mut room = Room::with_board(1, None);
    let main = room.main_thread();
    room.goes_to(1);
    room.at_board(OPEN);
    room.intend(Intent::Compose {
        thread: main,
        act: BoxAct::Upload { number: 1 },
    });
    room.desk.settle();
    room.uploads_for(main, 1, png());
    room.adds();
    let opened = room.new_task().expect("the box");
    assert_eq!(opened.message_box.images.len(), 1);
    assert!(room.message_box().images.is_empty());

    room.at_board(CLOSE);
    let main = room.talk_of(main);
    assert_eq!(main.message_box().images.len(), 1);
}

#[test]
fn the_box_opens_only_over_the_board_or_another_thread_and_closes_with_what_it_covers() {
    let mut room = Room::with_board(2, None);
    room.at_board(BoardAct::ShowMain);
    room.at_board(OPEN);
    assert!(room.new_task().is_none(), "in the main thread");

    room.at_board(BoardAct::ShowBoard);
    room.at_board(OPEN);
    assert!(room.new_task().is_some());
    room.goes_to(1);
    assert!(room.new_task().is_none(), "another view");

    room.at_board(OPEN);
    room.at_board(BoardAct::Switch { is_on: false });
    assert!(room.new_task().is_none(), "the mode goes off");
    room.at_board(OPEN);
    assert!(room.new_task().is_none(), "the mode is off");
}

#[test]
fn the_main_agent_needs_the_user_only_when_it_says_so() {
    let mut room = Room::with_board(1, None);
    let main = room.main_thread();
    assert!(!room.led_by().needs_user);
    room.sets_off(main, "go");
    let leading = room.led_by();
    assert_eq!(leading.column, Some(BoardColumn::Working));
    assert!(!leading.needs_user);

    room.hears(main, asks_permission(7));
    let leading = room.led_by();
    assert_eq!(leading.label, Some(BoardLabel::Permission));
    assert!(leading.needs_user);

    let mut room = Room::with_board(1, None);
    let main = room.main_thread();
    room.sets_off(main, "go");
    room.hears(main, said_anew("All is given out."));
    room.hears(main, ended());
    let leading = room.led_by();
    assert_eq!(leading.line, "All is given out.");
    assert!(!leading.needs_user, "a reply");
}

fn refused() -> (Room, u64) {
    let mut room = Room::with_board(1, None);
    let main = room.main_thread();
    room.goes_to(1);
    room.at_board(OPEN);
    room.does(Intent::Send(room.typed_in(main, "Icons are blurry")));
    room.at_board(CLOSE);
    room.opens(main);
    room.hears(main, failed(true));
    room.is_due(Purpose::SaveUnsent(ThreadId(main)));
    (room, main)
}

#[test]
fn a_message_that_came_back_is_told_until_the_box_is_empty() {
    let (mut room, main) = refused();
    let leading = room.led_by();
    assert_eq!(
        (&*leading.written, leading.is_back),
        ("Icons are blurry", true)
    );
    assert!(leading.needs_user);

    room.at_board(OPEN);
    room.does(Intent::Typed(room.typed_in(main, "")));
    assert!(!room.led_by().is_back);
}

#[test]
fn a_message_that_came_back_is_still_told_after_a_restart_and_a_draft_is_not() {
    let (room, main) = refused();
    let mut room = room.restart();
    room.offers_agents(&[("fake", true)]);
    let leading = room.led_by();
    assert_eq!(
        (&*leading.written, leading.is_back),
        ("Icons are blurry", true)
    );

    room.at_board(OPEN);
    assert!(room.led_by().is_back);
    room.does(Intent::Typed(room.typed_in(main, "")));
    room.does(Intent::Typed(room.typed_in(main, "only a draft")));
    room.at_board(CLOSE);
    let mut room = room.restart();
    room.offers_agents(&[("fake", true)]);
    assert!(!room.led_by().is_back);
}

#[test]
fn a_message_that_the_user_stopped_before_it_went_needs_nobody() {
    let mut room = Room::with_board(1, None);
    let main = room.main_thread();
    room.does(Intent::Send(room.typed_in(main, "Icons are blurry")));
    room.does(Intent::Stop { thread: main });
    let leading = room.led_by();
    assert!(!leading.is_back && !leading.needs_user);
    room.is_due(Purpose::SaveUnsent(ThreadId(main)));
    assert_eq!(room.kept_text(main), "Icons are blurry");
}

#[test]
fn a_task_can_be_done_in_its_conversation_with_the_mode_off() {
    let mut room = Room::with_board(2, None);
    room.turn_says(1, "Shall I?");
    room.at_board(BoardAct::Switch { is_on: false });
    let here = |room: &mut Room| {
        room.cards();
        room.desk.board_of_apparatus(Some(ThreadId(1))).here
    };
    assert!(here(&mut room).is_none(), "no task");

    room.desk
        .store
        .change(|saved| saved.threads[0].task = Some(Default::default()));
    let card = here(&mut room).expect("the foot of a task");
    assert_eq!(
        (card.can_move, card.can_be_ready, card.go),
        (true, false, None)
    );
    room.at_board(BoardAct::Move {
        thread: 1,
        to: BoardPlace::Done,
    });
    assert_eq!(room.open(), Some(1));
    let card = here(&mut room).expect("the foot of a task");
    assert_eq!(card.column, BoardColumn::Done);

    room.starts_turn("again");
    let card = here(&mut room).expect("the foot of a task");
    assert!(!card.can_move, "it works");
    room.hears(1, ended());
}
