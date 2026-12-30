use serde_json::json;

use super::Room;
use crate::link::intent::{Choice, Intent, PickedAnswer, TypedAnswer};
use crate::link::standing::Ask;
use crate::server::command::Command;
use crate::server::event::{Event, Update};

pub(super) const REQUEST: u64 = 7;

impl Room {
    pub(super) fn is_asked(&mut self) {
        let talk = self.talk();
        if talk.has_to_deliver() && !talk.thread.is_busy() {
            self.read();
        }
        self.types(1, "ask me");
        let choice = |label: &str| json!({ "label": label, "description": "" });
        let question = |text: &str, multiple: bool| {
            let choices = [choice("one"), choice("two")];
            json!({ "header": "", "text": text, "multiple": multiple, "choices": choices })
        };
        let asked = json!({
            "request": REQUEST,
            "tool": { "id": "ask", "title": "Asks" },
            "questions": [question("first", false), question("second", true)],
        });
        let asked = serde_json::from_value(asked).expect("a question");
        let connection = self.desk.connection.clone();
        let talk = self.talk_mut();
        talk.set_connection(connection);
        let thread = talk.id();
        talk.apply(Event::Update {
            thread,
            update: Update::Question(asked),
        });
    }

    pub(super) fn ask(&self) -> Option<Ask> {
        let talk = self.talk();
        talk.standing().requests.pop().map(|request| request.ask)
    }

    fn replies(&self) -> Vec<Option<usize>> {
        let commands = self.commands.try_iter();
        let replies = commands.filter_map(|command| match command {
            Command::Reply { answers, .. } => Some(answers.map(|answers| answers.len())),
            _ => None,
        });
        replies.collect()
    }

    fn picks(&mut self, question: u32, choice: Choice) {
        let (thread, request) = (self.thread(), REQUEST);
        self.intend(Intent::Pick(PickedAnswer {
            thread,
            request,
            question,
            choice,
        }));
    }
}

#[test]
fn a_question_waits_until_the_user_declines_it() {
    let mut room = Room::new();
    room.is_asked();
    assert!(room.ask().is_some());
    assert_eq!(room.replies(), []);

    let (thread, request) = (room.thread(), REQUEST);
    room.intend(Intent::Decline {
        thread: thread + 1,
        request,
    });
    assert!(room.ask().is_some());
    room.intend(Intent::Decline { thread, request });
    assert_eq!(room.ask(), None);
    assert_eq!(room.replies(), [None]);
}

#[test]
fn a_reply_goes_only_when_every_question_has_an_answer() {
    let mut room = Room::new();
    room.is_asked();
    let (thread, request) = (room.thread(), REQUEST);
    room.picks(0, Choice::Offered { at: 1 });
    room.intend(Intent::Reply { thread, request });
    assert_eq!(room.replies(), []);

    room.intend(Intent::TypeOther(TypedAnswer {
        thread,
        request,
        question: 1,
        text: "mine".to_string(),
    }));
    let Some(Ask::Questions {
        questions,
        is_ready,
    }) = room.ask()
    else {
        panic!("a question");
    };
    assert!(is_ready);
    assert_eq!(questions[0].picked, [1]);
    assert!(questions[1].is_other);
    assert_eq!(questions[1].typed, "mine");

    room.intend(Intent::Reply { thread, request });
    assert_eq!(room.replies(), [Some(2)]);
}
