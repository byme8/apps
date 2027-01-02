use serde_json::{Value, json};

use super::LONGEST_WAIT;
use super::hand::{App, update};
use crate::server::command::Command;
use crate::thread::ThreadId;

const CALLER: u64 = 1;

impl App {
    pub fn calls(&mut self, thread: u64, what: &Value) -> u64 {
        self.hand.calls += 1;
        let call = self.hand.calls;
        let data = json!({ "call": call, "what": what });
        let told = json!({ "event": "harnessCall", "data": data });
        let event = update(ThreadId(thread), told);
        self.room.desk.route(event);
        self.room.desk.hear_touched();
        call
    }

    pub fn answer_to(&self, wanted: u64) -> Option<Value> {
        let mut heard = self.hand.heard.iter();
        heard.find_map(|command| match command {
            Command::Called { call, called, .. } if *call == wanted => {
                Some(serde_json::to_value(called).expect("an answer"))
            }
            _ => None,
        })
    }

    pub fn call(&mut self, what: &Value) -> Value {
        self.call_by(CALLER, what)
    }

    pub fn call_by(&mut self, caller: u64, what: &Value) -> Value {
        let call = self.calls(caller, what);
        loop {
            self.settle();
            if let Some(answer) = self.answer_to(call) {
                return answer;
            }
            let note = self.room.notes.recv_timeout(LONGEST_WAIT);
            self.room.desk.take(note.expect("an answer in time"));
        }
    }
}
