mod agents_list;
mod choice;
mod create;
mod folder;
mod groups;
mod list;
mod mode;
mod organise;
mod place;
mod read;
mod send;
mod settle;
mod stop;
mod task;
mod words;

use std::collections::HashMap;
use std::path::PathBuf;

use crate::desk::symbols::{Asked, Sources, Wanted as WantedEdit};
use crate::desk::{Desk, Note, aside};
use crate::harness::Harness;
use crate::list::model::Mark;
use crate::server::harness_call::{Called, HarnessCall, Wished};
use crate::thread::ThreadId;
use crate::thread::opening::Picked;
use crate::thread::opening::offer::Offer;
use crate::thread::options::MODE;
use create::LookedUp;
use groups::Change;
use read::Wanted;
use words::{MOST_SHOWN, about, and_more, done, joined, on_one_line, quoted, refused, title_of};

const NOTHING_READ: &str = "Harness is closing, so nothing was read.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caller {
    pub thread: ThreadId,
    pub call: u64,
    pub run: u64,
}

pub enum Looked {
    Start {
        wished: Box<Wished>,
        folder: Result<PathBuf, String>,
        offer: Option<Box<Offer>>,
    },
    Agents(Vec<(Harness, Option<Offer>)>),
    Read {
        asked: ThreadId,
        text: Result<String, String>,
    },
    Symbols(Result<String, String>),
    Edited(Called),
}

impl Desk {
    pub(in crate::desk) fn present_options(&self, thread: ThreadId) -> Picked {
        let Some(talk) = self.talks.get(&thread) else {
            return Picked::default();
        };
        let mut present = talk.thread.picked().clone();
        let agreed = talk.thread.options().agreed().iter();
        present
            .extend(agreed.filter_map(|option| Some((option.id.clone(), option.value.clone()?))));
        if talk.thread.mode_due().is_some() {
            present.remove(MODE);
        }
        present
    }

    pub(in crate::desk) fn serve(&mut self, caller: Caller, what: HarnessCall) {
        self.tell_names();
        match what {
            HarnessCall::ShowPage(_) => {}
            HarnessCall::CreateThread(wished) => self.create_called(caller, &wished),
            HarnessCall::GiveTask(wished) => self.give_called(caller, &wished),
            HarnessCall::Report(report) => self.report_called(caller, &report),
            HarnessCall::ListAgents => self.agents_called(caller),
            HarnessCall::StopThread { thread } => self.stop_called(caller, thread),
            HarnessCall::SettleThread { thread, below } => {
                self.settle_called(caller, thread, below);
            }
            HarnessCall::ListThreads { from } => {
                let called = self.listed_for(caller.thread, from.unwrap_or(0));
                self.answer_call(caller, called);
            }
            HarnessCall::ReadThread {
                thread,
                position,
                count,
                from,
            } => self.read_called(caller, Wanted::new(thread, position, count, from)),
            HarnessCall::SendMessage { thread, text } => self.send_called(caller, thread, &text),
            HarnessCall::OrganiseThreads { threads, place } => {
                self.organise_called(caller, &threads, &place);
            }
            HarnessCall::CreateGroup { name } => self.create_group_called(caller, &name),
            HarnessCall::EditGroup {
                group,
                name,
                notes,
                revision,
            } => {
                let change = Change {
                    name: name.as_deref(),
                    notes: notes.as_deref(),
                    revision,
                };
                self.edit_group_called(caller, &group, &change);
            }
            HarnessCall::Outline { place, paths, from } => {
                self.symbols_called(caller, place, Asked::Outline { paths }, from);
            }
            HarnessCall::ReadSymbol {
                place,
                address,
                from,
            } => self.symbols_called(caller, place, Asked::Read { address }, from),
            HarnessCall::SearchSymbols { place, query, from } => {
                self.symbols_called(caller, place, Asked::Search { query }, from);
            }
            HarnessCall::SymbolUses {
                place,
                text,
                partial,
                from,
            } => self.symbols_called(caller, place, Asked::Uses { text, partial }, from),
            HarnessCall::PlanEdit { folder, changes } => {
                self.edit_called(caller, folder, changes, WantedEdit::Plan);
            }
            HarnessCall::EditSymbols {
                folder,
                changes,
                approved,
            } => self.edit_called(caller, folder, changes, WantedEdit::Write { approved }),
            HarnessCall::IndexedFiles { folder, paths } => {
                self.sources_called(caller, Sources::Indexed { folder, paths });
            }
            HarnessCall::SourceFiles { folder } => {
                self.sources_called(caller, Sources::Files { folder });
            }
            HarnessCall::KeepSources { folder, run } => {
                self.sources_called(caller, Sources::Keep { folder, run });
            }
            HarnessCall::CompareSources { run } => {
                self.sources_called(caller, Sources::Compare { run });
            }
            HarnessCall::RunEnded { run, name, report } => {
                self.run_ended(caller, run.as_deref(), &name, report);
            }
        }
    }

    pub(in crate::desk) fn look(
        &self,
        caller: Caller,
        look: impl FnOnce() -> Looked + Send + 'static,
    ) {
        let inbox = self.inbox.clone();
        aside("harness-tool", move || {
            let what = Box::new(look());
            let _ = inbox.send(Note::Looked { caller, what });
        });
    }

    pub(in crate::desk) fn looked(&mut self, caller: Caller, what: Looked) {
        if self.store.thread(caller.thread).is_none() {
            return;
        }
        self.tell_names();
        let called = match what {
            Looked::Start {
                wished,
                folder,
                offer,
            } => {
                let folder = Some(folder);
                let offer = offer.map(|offer| *offer);
                self.start_asked(caller.thread, &wished, LookedUp { folder, offer })
            }
            Looked::Agents(agents) => self.agents_answer(caller.thread, agents),
            Looked::Read { asked, text } => self.read_answer(asked, text),
            Looked::Symbols(answer) => answer.into(),
            Looked::Edited(called) => called,
        };
        self.answer_call(caller, called);
    }

    fn listed_for(&self, caller: ThreadId, from: usize) -> Called {
        if self.leaving.is_some() {
            return refused(NOTHING_READ);
        }
        let saved = self.store.saved();
        let threads = saved.threads.iter().map(|record| record.id);
        let marks: HashMap<ThreadId, Mark> = threads
            .map(|thread| (thread, self.mark_now(thread)))
            .collect();
        let name_of = |harness: &str| self.names.of(harness).to_string();
        let records = saved.threads.iter();
        let cards = records.filter_map(|record| Some((record.id, self.card(record)?)));
        let shown = list::Shown {
            marks,
            cards: cards.collect(),
            caller,
        };
        list::answer(saved, &shown, name_of, from)
    }
}
