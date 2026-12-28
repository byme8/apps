use crate::desk::tests::Room;
use crate::desk::tests::support::ended;
use crate::link::around::together::{Place, Writer};
use crate::link::change::{Row, Voice};
use crate::link::intent::Intent;
use crate::server::command::Command;
use crate::server::event::Event;
use crate::thread::ThreadId;
use crate::thread::message::{Message, Sender};

impl Room {
    fn rows_of(&self, thread: u64) -> Vec<Row> {
        let talk = self.talk_of(thread);
        let entries = talk.thread.transcript().entries().iter();
        entries
            .map(|entry| talk.row_in(None, entry, || None))
            .collect()
    }

    fn prompts(&mut self) -> Vec<Option<String>> {
        let mut contexts = Vec::new();
        for command in self.to_agents() {
            if let Command::Prompt {
                thread,
                message,
                context,
                ..
            } = command
            {
                contexts.push(context);
                self.desk.route(Event::Taken { thread, message });
            }
        }
        self.pump();
        contexts
    }
}

#[test]
fn a_message_sent_right_after_a_move_carries_the_notes_of_the_new_group() {
    let mut room = Room::made(1, |saved| {
        let group = super::grouped(saved, "Release", &[]);
        let written = saved.change_notes(group, "Ship it.\n\nOn Friday.", 0, None);
        written.expect("the notes");
    });
    let place = Place::Group { group: 2 };
    room.intend(Intent::Move { thread: 1, place });
    room.intend(Intent::Send(room.typed_in(1, "go")));
    room.pump();
    room.opens(1);
    let contexts = room.prompts();
    let context = contexts[0].as_deref().expect("the notes");
    assert!(context.contains("Ship it.\n\nOn Friday."), "{context}");
    let notes = Row::Notes {
        line: "Sent the notes of \u{201C}Release\u{201D} to Fake agent.".to_string(),
        text: "Ship it.\n\nOn Friday.".to_string(),
    };
    assert!(room.rows_of(1).contains(&notes), "{:?}", room.rows_of(1));

    room.hears(1, ended());
    room.does(Intent::DeleteGroup { group: 2 });
    room.confirms("Delete");
    room.does(Intent::Send(room.typed_in(1, "go on")));
    assert_eq!(room.prompts().len(), 1);
    let gone = "Told Fake agent that the earlier group notes no longer count.";
    let is_told =
        |row: &Row| matches!(row, Row::Text { voice: Voice::Note, text, .. } if text == gone);
    assert!(room.rows_of(1).iter().any(is_told), "{:?}", room.rows_of(1));
}

#[test]
fn a_message_of_an_agent_names_its_thread_as_it_is_called_now() {
    let mut room = Room::with(2, Some(1));
    let from = |thread: u64, title: &str| Message {
        from: Some(Sender {
            thread: ThreadId(thread),
            title: title.to_string(),
        }),
        ..Message::plain("done")
    };
    for message in [from(2, "Before"), from(9, "Gone")] {
        assert!(room.talk_mut().submit(message));
        room.pump();
        if room.talk().thread.is_held() {
            room.opens(1);
        }
        room.prompts();
        room.hears(1, ended());
    }
    let writers: Vec<Writer> = room
        .rows_of(1)
        .into_iter()
        .filter_map(|row| match row {
            Row::Text { from, .. } => from,
            _ => None,
        })
        .collect();
    let writer = |thread, title: &str, is_there| Writer {
        thread,
        title: title.to_string(),
        is_there,
    };
    assert_eq!(
        writers,
        [writer(2, "Thread 2", true), writer(9, "Gone", false)]
    );
}

#[test]
fn a_parent_that_was_folded_over_the_open_thread_is_folded_after_a_restart() {
    let mut room = Room::with_below(3);
    room.goes_to(2);
    room.does(Intent::FoldThread {
        thread: 1,
        is_folded: true,
    });
    let room = room.restart();
    assert_eq!(room.open(), Some(2));
    assert!(room.record(1).is_some_and(|record| record.folded));
}
