use serde_json::{Value, json};

use super::Room;
use crate::link::change::{Outcome, Row};
use crate::link::intent::Choice;
use crate::link::standing::{Ask, Question};
use crate::server::command::{Answer, Command};
use crate::server::event::{Event, Refused};
use crate::thread::state::State;
use crate::thread::transcript::{Content, Speaker};

const REQUEST: u64 = 7;

impl Room {
    fn is_asked(&mut self, several: &[bool]) {
        let choice = |label: &str| json!({ "label": label, "description": "" });
        let questions: Vec<Value> = several
            .iter()
            .map(|multiple| {
                let choices = [choice("one"), choice("two")];
                json!({ "header": "", "text": "?", "multiple": multiple, "choices": choices })
            })
            .collect();
        let tool = json!({ "id": "ask", "title": "Asks" });
        let asked = json!({ "request": REQUEST, "tool": tool, "questions": questions });
        self.hears("question", asked);
    }

    pub(super) fn is_asked_to_allow(&mut self, request: u64, tool: &str) {
        let tool = json!({ "id": tool, "title": tool });
        let choices = json!([{ "id": "yes", "name": "Yes", "allows": true }]);
        let asked = json!({ "request": request, "tool": tool, "choices": choices });
        self.hears("permission", asked);
    }

    fn questions(&self) -> (Vec<Question>, bool) {
        match self.talk.standing().requests.pop().map(|open| open.ask) {
            Some(Ask::Questions {
                questions,
                is_ready,
            }) => (questions, is_ready),
            _ => panic!("open questions"),
        }
    }

    fn picks(&mut self, question: u32, at: u32) -> Vec<u32> {
        self.talk.pick(REQUEST, question, Choice::Offered { at });
        self.questions().0[question as usize].picked.clone()
    }

    fn replies(&self) -> Vec<Option<Vec<Answer>>> {
        let commands = self.commands.try_iter();
        let replies = commands.filter_map(|command| match command {
            Command::Reply { answers, .. } => Some(answers),
            _ => None,
        });
        replies.collect()
    }

    fn is_refused(&mut self, request: u64, still_open: bool) {
        let message = "It came too late.".to_string();
        let refused = Some(Refused {
            message,
            still_open,
        });
        let thread = self.talk.id();
        self.talk.apply(Event::RequestAnswered {
            thread,
            request,
            refused,
        });
    }

    fn last_note(&self) -> String {
        let entries = self.talk.thread.transcript().entries();
        match entries.last().map(|entry| &entry.content) {
            Some(Content::Text(text)) if text.speaker == Speaker::Note => text.text.clone(),
            _ => panic!("a note"),
        }
    }
}

#[test]
fn one_answer_replaces_the_other_and_several_are_ticked_on_and_off() {
    let mut room = Room::working();
    room.is_asked(&[false, true]);
    assert_eq!(room.picks(0, 0), [0]);
    assert_eq!(room.picks(0, 1), [1]);
    assert!(!room.questions().1);
    assert_eq!(room.picks(1, 1), [1]);
    assert_eq!(room.picks(1, 0), [0, 1]);
    assert_eq!(room.picks(1, 1), [0]);
    assert!(room.questions().1);
}

#[test]
fn typing_picks_the_own_answer_and_a_blank_one_is_no_answer() {
    let mut room = Room::working();
    room.is_asked(&[false]);
    room.picks(0, 0);
    room.talk.type_other(REQUEST, 0, " mine ");
    let (questions, is_ready) = room.questions();
    assert_eq!((questions[0].is_other, is_ready), (true, true));
    assert!(questions[0].picked.is_empty());

    room.talk.type_other(REQUEST, 0, " ");
    assert!(!room.questions().1);
    room.talk.reply(REQUEST);
    assert!(room.replies().is_empty());

    room.talk.type_other(REQUEST, 0, " mine ");
    room.talk.reply(REQUEST);
    let [Some(answers)] = &room.replies()[..] else {
        panic!("one reply");
    };
    assert_eq!(answers[0].other.as_deref(), Some("mine"));
    assert!(answers[0].labels.is_empty());
}

#[test]
fn a_declined_question_is_answered_once_and_without_answers() {
    let mut room = Room::working();
    room.is_asked(&[false]);
    room.picks(0, 0);
    room.talk.decline(REQUEST);
    room.talk.decline(REQUEST);
    room.talk.reply(REQUEST);
    assert!(matches!(room.replies()[..], [None]));
    assert!(room.talk.standing().requests.is_empty());
}

#[test]
fn a_refused_answer_opens_the_question_again_as_it_was_answered() {
    let mut room = Room::working();
    room.is_asked(&[false]);
    room.picks(0, 1);
    room.talk.type_other(REQUEST, 0, "mine");
    room.talk.reply(REQUEST);
    assert!(room.talk.standing().requests.is_empty());

    room.is_refused(REQUEST, true);
    let (questions, is_ready) = room.questions();
    assert_eq!((questions[0].typed.as_str(), is_ready), ("mine", true));
    assert_eq!(*room.talk.thread.state(), State::Waiting);
    let note = "Your answer was not accepted. It came too late. Answer the request again.";
    assert_eq!(room.last_note(), note);
}

#[test]
fn an_answer_that_came_too_late_leaves_only_a_note() {
    let mut room = Room::working();
    room.is_asked_to_allow(1, "a");
    room.talk.answer(1, "yes");
    room.is_refused(1, false);
    assert!(room.talk.standing().requests.is_empty());
    let note = "Your answer was not accepted. It came too late.";
    assert_eq!(room.last_note(), note);
}

#[test]
fn a_stop_closes_every_request_and_interrupts_the_agent_once() {
    let mut room = Room::working();
    room.is_asked_to_allow(1, "a");
    room.is_asked_to_allow(2, "b");
    room.is_asked(&[false]);
    assert_eq!(room.talk.standing().requests.len(), 3);

    room.talk.stop_by_user();
    assert!(room.talk.standing().requests.is_empty());
    for tool in ["a", "b", "ask"] {
        let Row::Tool { outcome, asks, .. } = room.row(room.key(tool)) else {
            panic!("a tool");
        };
        assert_eq!((outcome, asks), (Outcome::Cancelled, None));
    }
    let commands = room.commands.try_iter();
    let interrupts = commands.filter(|command| matches!(command, Command::Interrupt { .. }));
    assert_eq!(interrupts.count(), 1);
}
