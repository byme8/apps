use super::text::harmless;
use crate::store::record::{GroupRecord, NotesSeen};
use crate::thread::Thread;
use crate::thread::transcript::Speaker;

const TAGS: [&str; 3] = ["group_notes", "agent_message", "earlier_conversation"];
const HOW_TO_TAKE_THEM: &str = "the group of threads in Harness that this conversation belongs to. The user and the agents of its threads keep them for all threads of the group. They are background, not a request, and they replace all group notes that you got before. Where they differ from what the user writes in this conversation, the user's own words count.";
const NO_LONGER: &str = "<group_notes>\nThis conversation no longer has group notes. Those that you got before do not count any more.\n</group_notes>";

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
    fn due(&self, agent: &str) -> Option<CarriedNotes> {
        let (block, line, seen) = match &self.present {
            Some(present) if self.seen != Some(present.seen) => {
                let Present { seen, name, text } = present;
                let shown = name.split_whitespace().collect::<Vec<_>>().join(" ");
                let line =
                    format!("Sent the notes of \u{201C}{shown}\u{201D} to {agent}.\n\n{text}");
                (framed(name, text), line, Some(*seen))
            }
            None if self.seen.is_some() => {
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
    }

    pub fn notes_to_send(&self) -> Option<&str> {
        let notes = self.sent.as_ref()?.notes.as_ref()?;
        Some(&notes.block)
    }

    pub(in crate::thread) fn carry_notes(&mut self) {
        if let Some(sent) = &mut self.sent {
            sent.notes = self.notes.due(&self.agent);
        }
    }

    pub(in crate::thread) fn notes_taken(&mut self) {
        let sent = self.sent.as_mut();
        if let Some(notes) = sent.and_then(|sent| sent.notes.as_mut()) {
            let line = std::mem::take(&mut notes.line);
            notes.entry = Some(self.transcript.remark(Speaker::Notes, line));
            self.notes.seen = notes.seen;
        }
    }

    pub(in crate::thread) fn forget_notes(&mut self) {
        self.notes.seen = None;
        let sent = self.sent.as_mut();
        if let Some(notes) = sent.and_then(|sent| sent.notes.as_mut()) {
            notes.before = None;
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
