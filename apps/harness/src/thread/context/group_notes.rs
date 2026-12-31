use super::text::harmless;
use crate::store::record::{GroupId, GroupRecord, NotesSeen};
use crate::thread::Thread;
use crate::thread::message::{Message, MessageId};
use crate::thread::steering::InFlight;
use crate::thread::transcript::Speaker;
use crate::thread::transcript::notes::is_clear;

const TAGS: [&str; 6] = [
    "group_notes",
    "agent_message",
    "worker_report",
    "worker_runs",
    "earlier_conversation",
    "symbol_tools",
];
const HOW_TO_TAKE_THEM: &str = "the group of threads in Harness that this conversation belongs to. The user and the agents of its threads keep them for all threads of the group. They are background, not a request, and they replace all group notes that you got before. Where they differ from what the user writes in this conversation, the user's own words count.";
const NO_LONGER: &str = "<group_notes>\nThis conversation no longer has group notes. Those that you got before do not count any more.\n</group_notes>";
const UNCERTAIN: NotesSeen = NotesSeen {
    group: GroupId(0),
    revision: u64::MAX,
};

struct Present {
    seen: NotesSeen,
    name: String,
    text: String,
}

#[derive(Default)]
pub struct Notes {
    present: Option<Present>,
    seen: Option<NotesSeen>,
}

pub struct CarriedNotes {
    block: String,
    line: String,
    seen: Option<NotesSeen>,
    before: Option<NotesSeen>,
    entry: Option<u64>,
}

fn framed(name: &str, text: &str) -> String {
    let name = harmless(name.to_string(), &TAGS);
    let text = harmless(text.to_string(), &TAGS);
    format!(
        "<group_notes>\nThese are the notes of \u{201C}{name}\u{201D}, {HOW_TO_TAKE_THEM}\n\n{text}\n</group_notes>"
    )
}

impl Notes {
    fn due(&self, agent: &str, known: Option<NotesSeen>) -> Option<CarriedNotes> {
        let (block, line, seen) = match &self.present {
            Some(present) if known != Some(present.seen) => {
                let Present { seen, name, text } = present;
                let shown = name.split_whitespace().collect::<Vec<_>>().join(" ");
                let line =
                    format!("Sent the notes of \u{201C}{shown}\u{201D} to {agent}.\n\n{text}");
                (framed(name, text), line, Some(*seen))
            }
            None if known.is_some() => {
                let line = format!("Told {agent} that the earlier group notes no longer count.");
                (NO_LONGER.to_string(), line, None)
            }
            _ => return None,
        };
        Some(CarriedNotes {
            block,
            line,
            seen,
            before: self.seen,
            entry: None,
        })
    }
}

impl Thread {
    pub fn recall_notes(&mut self, seen: Option<NotesSeen>) {
        self.notes.seen = seen;
    }

    pub fn heed_notes(&mut self, group: Option<&GroupRecord>) {
        let Some(group) = group.filter(|group| !group.notes.is_empty()) else {
            self.notes.present = None;
            return;
        };
        let seen = NotesSeen {
            group: group.id,
            revision: group.revision,
        };
        let present = self.notes.present.as_ref();
        if present.is_some_and(|present| present.seen == seen && present.name == group.name) {
            return;
        }
        self.notes.present = Some(Present {
            seen,
            name: group.name.clone(),
            text: group.notes.clone(),
        });
    }

    pub fn notes_seen(&self) -> Option<NotesSeen> {
        self.notes.seen
    }

    pub fn wrote_notes(&mut self, seen: Option<NotesSeen>) {
        self.notes.seen = seen;
        let sent = self.sent.as_mut();
        if let Some(notes) = sent.and_then(|sent| sent.notes.as_mut()) {
            notes.seen = seen;
            notes.before = seen;
        }
        let mut steered = self.steering.steered.iter().rev();
        if let Some(older) = steered.find_map(|sent| sent.notes.as_ref()) {
            self.notes.seen = older.seen;
        }
    }

    pub fn notes_to_send(&self, id: MessageId) -> Option<&str> {
        let mut in_flight = self.sent.iter().chain(&self.steering.steered);
        let sent = in_flight.find(|sent| sent.outgoing.id == id)?;
        sent.notes.as_ref().map(|notes| notes.block.as_str())
    }

    pub(in crate::thread) fn notes_to_steer(&self, message: &Message) -> Option<CarriedNotes> {
        if message.from.is_none() && message.text.trim_start().starts_with('/') {
            return None;
        }
        let in_flight = self.sent.iter().chain(&self.steering.steered);
        let in_flight: Vec<&InFlight> = in_flight.collect();
        let clears = |sent: &&InFlight| {
            let ahead = &sent.outgoing.message;
            ahead.from.is_none() && is_clear(&ahead.text)
        };
        let cleared = in_flight.iter().rposition(clears);
        let known = self.notes.seen.filter(|_| cleared.is_none());
        let due = self.notes.due(&self.agent, known)?;
        let mut on_the_way = in_flight[cleared.map_or(0, |at| at + 1)..]
            .iter()
            .filter(|sent| cleared.is_some() || !sent.is_taken)
            .filter_map(|sent| sent.notes.as_ref());
        let is_on_the_way = on_the_way.any(|notes| notes.seen == due.seen);
        (!is_on_the_way).then_some(due)
    }

    pub(in crate::thread) fn carry_notes(&mut self) {
        if let Some(sent) = &mut self.sent {
            sent.notes = self.notes.due(&self.agent, self.notes.seen);
        }
    }

    pub(in crate::thread) fn notes_taken(&mut self, id: MessageId) {
        let mut in_flight = self.sent.iter_mut().chain(&mut self.steering.steered);
        let sent = in_flight.find(|sent| sent.outgoing.id == id);
        if let Some(notes) = sent.and_then(|sent| sent.notes.as_mut()) {
            let line = std::mem::take(&mut notes.line);
            notes.entry = Some(self.transcript.remark(Speaker::Notes, line));
            self.notes.seen = notes.seen;
        }
    }

    pub(in crate::thread) fn forget_notes(&mut self) {
        self.notes.seen = None;
        let in_flight = self.sent.iter_mut().chain(&mut self.steering.steered);
        for notes in in_flight.filter_map(|sent| sent.notes.as_mut()) {
            notes.before = None;
        }
    }

    pub(in crate::thread) fn doubt_notes(&mut self) {
        self.notes.seen = self.notes.seen.map(|_| UNCERTAIN);
    }

    pub(in crate::thread) fn doubt_steered_notes(&mut self, steered: &[InFlight]) {
        self.take_back_notes(steered);
        if steered
            .iter()
            .any(|sent| sent.is_taken && sent.notes.is_some())
        {
            self.notes.seen = Some(UNCERTAIN);
        }
    }

    pub(in crate::thread) fn steered_notes_unread(&mut self) {
        let taken = self.steering.steered.iter().rev();
        for notes in taken.filter_map(|sent| sent.notes.as_ref()) {
            if self.notes.seen == notes.seen {
                self.notes.seen = notes.before;
            }
        }
    }

    pub(in crate::thread) fn take_back_notes(&mut self, returned: &[InFlight]) {
        let taken = returned.iter().rev().filter(|sent| sent.is_taken);
        for notes in taken.filter_map(|sent| sent.notes.as_ref()) {
            if self.notes.seen == notes.seen {
                self.notes.seen = notes.before;
            }
            if let Some(entry) = notes.entry {
                self.transcript.withdraw_note(entry);
            }
        }
    }

    pub(in crate::thread) fn notes_unread(&mut self, notes: Option<&CarriedNotes>) {
        if let Some(notes) = notes {
            self.notes.seen = notes.before;
        }
    }

    pub(in crate::thread) fn withdraw_notes(&mut self, notes: Option<&CarriedNotes>) {
        self.notes_unread(notes);
        if let Some(entry) = notes.and_then(|notes| notes.entry) {
            self.transcript.withdraw_note(entry);
        }
    }
}
