use crate::link::compose::message_box::Insert;
use crate::link::standing::{Composed, Given};
use crate::thread::citation::{self, Citation};

struct Returned {
    number: u32,
    text: String,
}

pub struct Draft {
    pub cited: citation::Draft,
    number: u32,
    returned: Vec<Returned>,
    typed: String,
    at_end: Vec<Returned>,
    inserts: Vec<Insert>,
    inserted: u32,
    late: Vec<Late>,
}

struct Late {
    insert: u32,
    given: u32,
}

pub fn joined<'a>(texts: impl Iterator<Item = &'a str>) -> String {
    let texts: Vec<&str> = texts.filter(|text| !text.is_empty()).collect();
    texts.join("\n")
}

impl Draft {
    pub fn kept(text: String, citations: Vec<Citation>) -> Self {
        let mut cited = citation::Draft::default();
        cited.give_back(citations);
        Self {
            cited,
            number: 1,
            returned: vec![Returned { number: 1, text }],
            typed: String::new(),
            at_end: Vec::new(),
            inserts: Vec::new(),
            inserted: 0,
            late: Vec::new(),
        }
    }

    pub fn text(&self) -> String {
        let returned = self.returned.iter().map(|returned| returned.text.as_str());
        let at_end = self.at_end.iter().map(|returned| returned.text.as_str());
        joined(returned.chain([self.typed.as_str()]).chain(at_end))
    }

    pub fn with_inserts(&self) -> String {
        let text = self.text();
        let inserts = self.inserts.iter().map(|insert| insert.text.as_str());
        joined([text.as_str()].into_iter().chain(inserts))
    }

    pub fn inserts(&self) -> &[Insert] {
        &self.inserts
    }

    pub fn insert(&mut self, text: String) {
        if !text.is_empty() {
            self.inserted += 1;
            self.inserts.push(Insert {
                number: self.inserted,
                text,
            });
        }
    }

    pub fn has_inserted(&mut self, number: u32) {
        self.inserts.retain(|insert| insert.number != number);
        if let Some(at) = self.late.iter().position(|late| late.insert == number) {
            let Late { given, .. } = self.late.remove(at);
            self.at_end.retain(|returned| returned.number != given);
        }
    }

    pub fn let_go_inserts(&mut self) -> bool {
        let inserts = std::mem::take(&mut self.inserts);
        let has_some = !inserts.is_empty();
        for Insert { number, text } in inserts {
            let returned = self.returned(text);
            self.at_end.push(returned);
            self.late.push(Late {
                insert: number,
                given: self.number,
            });
        }
        has_some
    }

    pub fn composed(&self) -> Composed {
        let given = self
            .returned
            .iter()
            .chain(&self.at_end)
            .map(|returned| Given {
                number: returned.number,
                text: returned.text.clone(),
            });
        Composed {
            number: self.number,
            text: self.text(),
            given: given.collect(),
        }
    }

    pub fn typed(&mut self, based_on: u32, text: String) {
        self.returned.retain(|returned| returned.number > based_on);
        self.at_end.retain(|returned| returned.number > based_on);
        self.late.retain(|late| late.given > based_on);
        self.typed = text;
        if based_on < self.number {
            self.number += 1;
        }
    }

    pub fn sent(&mut self, based_on: u32) {
        self.typed(based_on, String::new());
    }

    fn returned(&mut self, text: String) -> Returned {
        self.number += 1;
        Returned {
            number: self.number,
            text,
        }
    }

    pub fn put_first(&mut self, text: String) {
        if text.is_empty() {
            return;
        }
        let returned = self.returned(text);
        self.returned.insert(0, returned);
    }

    pub fn put_last(&mut self, text: String) {
        if text.is_empty() {
            return;
        }
        let returned = self.returned(text);
        self.returned.push(returned);
    }
}
