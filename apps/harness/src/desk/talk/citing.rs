use super::Talk;
use crate::thread::citation::{self, Citation};
use crate::thread::cited_message;
use crate::thread::message::Message;

pub(super) fn put_together(citations: Vec<Citation>, message: Message) -> Message {
    let mut cited = citation::Draft::default();
    cited.give_back(citations);
    Message {
        text: cited.message(&message.text),
        ..message
    }
}

fn is_same(held: &Citation, sent: &Citation) -> bool {
    let is_quoted = held.quote == sent.quote && held.source == sent.source;
    is_quoted && held.comment.trim() == sent.comment
}

impl Talk {
    pub fn cite(&mut self, citation: Citation) {
        self.draft.cited.add(citation);
        self.unsent_changed();
    }

    pub fn comment(&mut self, citation: u64, text: &str) {
        self.draft.cited.set_comment(citation, text);
        self.unsent_changed();
    }

    pub fn uncite(&mut self, citation: u64) {
        self.draft.cited.remove(citation);
        self.unsent_changed();
    }

    pub(super) fn unsent_citations(&self) -> impl Iterator<Item = &Citation> {
        let cited = self.draft.cited.citations().iter();
        let parked = self.parked.citations();
        parked.chain(cited.map(|drafted| &drafted.citation))
    }

    pub(super) fn take_citations(&mut self) -> Vec<Citation> {
        let cited = std::mem::take(&mut self.draft.cited);
        let cited = cited.citations().iter();
        cited.map(|drafted| drafted.citation.clone()).collect()
    }

    pub(super) fn taken_apart(&mut self, message: Message) -> Message {
        match cited_message::parse(&message.text) {
            Some((citations, text)) => {
                self.draft.cited.give_back(citations);
                Message { text, ..message }
            }
            None => message,
        }
    }

    pub(super) fn has_cited(&self, message: &Message) -> bool {
        let unsent = self.unsent_text();
        let Some((citations, text)) = cited_message::parse(&message.text) else {
            return message.has_lines_in(&unsent);
        };
        let is_held = |sent| self.unsent_citations().any(|held| is_same(held, sent));
        citations.iter().all(is_held) && Message::plain(&text).has_lines_in(&unsent)
    }
}
