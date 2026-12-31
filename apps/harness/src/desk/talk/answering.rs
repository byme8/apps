use std::collections::BTreeMap;

use super::Talk;
use crate::desk::Note;
use crate::link::intent::Choice;
use crate::server::command::{Answer, Command};
use crate::server::event::LookUp;
use crate::thread::context::look::{self, AT_ONCE, Search};
use crate::thread::question::Pick;
use crate::thread::tool_call::run::RunState;

pub type Searches = BTreeMap<u64, Search>;

impl Talk {
    pub fn answer(&mut self, request: u64, choice: &str) {
        if self.thread.answer(request) {
            self.command(Command::Answer {
                thread: self.thread.id,
                request,
                choice: choice.to_string(),
            });
        }
    }

    pub fn pick(&mut self, request: u64, question: u32, choice: Choice) {
        let pick = match choice {
            Choice::Offered { at } => Pick::Choice(at as usize),
            Choice::Other => Pick::Other,
        };
        self.thread.pick(request, question as usize, pick);
    }

    pub fn type_other(&mut self, request: u64, question: u32, text: &str) {
        self.thread.type_other(request, question as usize, text);
    }

    pub fn reply(&mut self, request: u64) {
        if let Some(answers) = self.thread.reply(request) {
            self.reply_with(request, Some(answers));
        }
    }

    pub fn decline(&mut self, request: u64) {
        if self.thread.answer_question(request) {
            self.reply_with(request, None);
        }
    }

    fn reply_with(&self, request: u64, answers: Option<Vec<Answer>>) {
        self.command(Command::Reply {
            thread: self.thread.id,
            request,
            answers,
        });
    }

    pub(super) fn look_up(&mut self, lookup: u64, what: LookUp) {
        match what {
            LookUp::Search { words } => {
                let names = self.thread.names().clone();
                let search = Search::new(&words, names, self.thread.asked_at());
                self.searches.insert(lookup, search);
                self.search_on(lookup);
            }
            LookUp::Read {
                position,
                count,
                from,
            } => {
                let transcript = self.thread.transcript();
                let text = look::read(transcript, position, count, from, self.thread.names());
                self.found(lookup, text);
            }
            LookUp::Run { id } => self.found(lookup, self.standing_of_run(&id).to_string()),
        }
    }

    fn standing_of_run(&self, id: &str) -> &'static str {
        let run = self.thread.worker_run(id);
        match run.map(|run| run.state) {
            None => "none",
            Some(RunState::Asked) => "asked",
            Some(_) => "held",
        }
    }

    pub fn search_on(&mut self, lookup: u64) {
        let Some(mut search) = self.searches.remove(&lookup) else {
            return;
        };
        if !self.thread.connected() {
            return;
        }
        if search.go_on(self.thread.transcript(), AT_ONCE) {
            self.searches.insert(lookup, search);
            let thread = self.thread.id;
            let _ = self.inbox.send(Note::SearchOn { thread, lookup });
        } else {
            self.found(lookup, search.answer());
        }
    }

    fn found(&self, lookup: u64, text: String) {
        self.command(Command::Found {
            thread: self.thread.id,
            lookup,
            text,
        });
    }
}
