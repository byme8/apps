use serde_json::Value;

use super::{LONGEST, Slot};
use crate::desk::note::Note;
use crate::desk::timers::Purpose;
use crate::desk::{Desk, aside};
use crate::pages::pack::words::words_in;
use crate::server::command::Command;
use crate::server::small::{SmallFailure, SmallPurpose};
use crate::store::database::STOPPED_READING;
use crate::store::pages::PageFile;
use crate::thread::ThreadId;
use crate::thread::sorting::{Piece, check, pieces, request};
use crate::thread::transcript::Transcript;

impl Desk {
    pub(super) fn begin_sorting(&mut self, thread: ThreadId) {
        let Some(record) = self.store.thread(thread) else {
            return;
        };
        let (harness, folder) = (record.harness.clone(), record.folder.clone());
        let talk = self.talks.get(&thread);
        let names = self.names.clone();
        let said = talk.and_then(|talk| talk.last_pieces(&names));
        let conversations = self.store.conversations();
        let reading = said
            .is_none()
            .then(|| conversations.read(thread, &harness, &folder));
        let number = self.sorting.number();
        let slot = Slot {
            number,
            harness: harness.clone(),
            entries: Vec::new(),
            shown: 0,
            is_asked: false,
        };
        self.sorting.running.insert(thread, slot);
        self.timers.set(Purpose::Sorting(thread), LONGEST);
        let (inbox, data) = (self.inbox.clone(), self.store.folder().to_path_buf());
        let read = move || -> Result<Vec<Piece>, String> {
            if let Some(said) = said {
                return Ok(said);
            }
            let kept = reading.and_then(|reading| reading.recv().ok());
            let kept = kept.unwrap_or_else(|| Err(STOPPED_READING.to_string()))?;
            let (mut transcript, _) = Transcript::kept(kept.last, kept.entries);
            transcript.speak_for(&harness.as_str().into());
            Ok(pieces(
                transcript.entries(),
                transcript.last_break(),
                &names,
            ))
        };
        let page = move |entry| words_in(&PageFile { thread, entry }.path(&data));
        aside("harness-sorting", move || {
            let written = |pieces: Vec<Piece>| {
                let pieces = pieces.into_iter();
                pieces.map(|piece| piece.written(&page)).collect()
            };
            let _ = inbox.send(Note::ToSort {
                thread,
                number,
                entries: read().map(written),
            });
        });
    }

    pub(in crate::desk) fn read_to_sort(
        &mut self,
        thread: ThreadId,
        number: u64,
        entries: Result<Vec<String>, String>,
    ) {
        let Some(slot) = self.sorting.slot(thread, number) else {
            return;
        };
        match entries {
            Ok(entries) => {
                let is_empty = entries.is_empty();
                slot.entries = entries;
                if is_empty {
                    self.write_down(thread, |record| record.has_talked = false);
                }
                self.ask_to_sort(thread);
            }
            Err(why) => {
                eprintln!("harness: thread {} is not sorted: {why}", thread.0);
                self.give_up_sorting(thread);
            }
        }
    }

    fn ask_to_sort(&mut self, thread: ThreadId) {
        let number = self.sorting.number();
        let Some(slot) = self.sorting.running.get_mut(&thread) else {
            return;
        };
        let all = slot.entries.len();
        let shown = (slot.shown * 2).max(1).min(all);
        if shown == slot.shown {
            self.place_sorted(thread, None);
            return;
        }
        let Some(connection) = &self.connection else {
            self.give_up_sorting(thread);
            return;
        };
        slot.shown = shown;
        slot.number = number;
        slot.is_asked = true;
        let request = request(number, &slot.entries[all - shown..]);
        connection.send(Command::AskSmall {
            thread,
            purpose: SmallPurpose::Sorting,
            harness: slot.harness.clone(),
            instructions: request.instructions.to_string(),
            text: request.text,
            form: request.form,
            request: request.number,
        });
    }

    pub(in crate::desk) fn sorted(
        &mut self,
        thread: ThreadId,
        number: u64,
        outcome: Result<Value, SmallFailure>,
    ) {
        let Some(slot) = self.sorting.slot(thread, number) else {
            return;
        };
        slot.is_asked = false;
        let harness = slot.harness.clone();
        match outcome.map(check) {
            Ok(Some(Some(sorted))) => self.place_sorted(thread, Some(sorted)),
            Ok(Some(None)) => self.ask_to_sort(thread),
            Ok(None) => self.give_up_sorting(thread),
            Err(failure) => {
                if matches!(failure, SmallFailure::Limit | SmallFailure::SignIn) {
                    self.sorting.paused.insert(harness);
                }
                self.give_up_sorting(thread);
            }
        }
    }
}
