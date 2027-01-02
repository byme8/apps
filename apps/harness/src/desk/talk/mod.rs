mod answering;
mod applying;
mod by_guest;
mod by_hand;
pub mod choosing;
mod citing;
mod closing;
mod composing;
mod copy;
mod draft;
pub mod drawing;
mod files;
mod going;
pub mod images;
mod opening;
mod queueing;
mod sending;
mod standing;
mod starting_over;
#[cfg(test)]
mod tests;
mod viewing;
pub mod written;

use std::path::PathBuf;
use std::sync::Arc;

use flume::Sender;

use super::Note;
use crate::harness::Harness;
use crate::harness::level::Level;
use crate::harness::names::Names;
use crate::pages::pictures::Pictures;
use crate::server::command::Command;
use crate::server::connection::Connection;
use crate::server::event::OptionValue;
use crate::server::harness_call::HarnessCall;
use crate::store::database::Conversations;
use crate::store::record::{GroupRecord, NotesSeen, Record};
use crate::store::standing::{Briefing, Standing};
use crate::thread::ending::Course;
use crate::thread::message::{ImageFile, Message};
use crate::thread::opening::Picked;
use crate::thread::opening::offer::Offer;
use crate::thread::queue::Queue;
use crate::thread::unsent::Unsent;
use crate::thread::{Thread, ThreadId};
use answering::Searches;
use applying::Announced;
pub use by_guest::Way;
use by_hand::ByHand;
use choosing::Offers;
use copy::Copy;
use draft::Draft;
use drawing::Drawing;
use files::Files;
use images::Images;
use opening::Awaited;
use queueing::parked::Parked;
pub use queueing::{Fate, Stopped};
use viewing::ShownRuns;
use written::Written;

pub enum Told {
    Shown,
    Stirred,
    Woken,
    SaveSoon,
    UnsentChanged,
    ImagesLeft(Vec<ImageFile>),
    Offered,
    Prompted(String),
    TurnEnded,
    Turned(Course),
    Started,
    Forks(Message),
    PromptRemoved,
    PromptEdited(bool),
    Titled(String),
    SessionChanged(String),
    OptionPicked { id: String, value: OptionValue },
    OptionsChanged(Picked),
    Halted(bool),
    NotesSeen(Option<NotesSeen>),
    Briefed(Arc<Briefing>),
    ModeDue(Option<Level>),
    HarnessCall { call: u64, what: HarnessCall },
    Connect,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opener {
    User,
    Agent,
    Fork,
}

pub struct TalkStart<'a> {
    pub record: &'a Record,
    pub opener: Opener,
    pub group: Option<&'a GroupRecord>,
    pub conversations: Conversations,
    pub names: Arc<Names>,
    pub pictures: Pictures,
    pub inbox: Sender<Note>,
}

pub struct Talk {
    pub thread: Thread,
    pub draft: Draft,
    pub told: Vec<Told>,
    folder: PathBuf,
    has_symbols: bool,
    pictures: Pictures,
    harness: Option<Harness>,
    connection: Option<Connection>,
    conversations: Conversations,
    copy: Copy,
    kept_offer: Option<Offer>,
    halted: bool,
    waits: bool,
    is_fork_box: bool,
    is_due: bool,
    pub going: Option<&'static str>,
    asked: bool,
    awaited: Awaited,
    announced: Announced,
    drawing: Drawing,
    runs: ShownRuns,
    files: Files,
    in_box: Images,
    parked: Parked,
    offers: Offers,
    by_hand: Option<ByHand>,
    written: Written,
    searches: Searches,
    inbox: Sender<Note>,
}

impl Talk {
    pub fn open(start: TalkStart) -> Self {
        let TalkStart {
            record,
            opener,
            group,
            conversations,
            names,
            pictures,
            inbox,
        } = start;
        let mut thread = Thread::new(record.id);
        thread.know(names);
        thread.belong_to(&record.harness);
        thread.wants(record.picked());
        thread.owe_mode(record.mode_due);
        thread.heed_task(record.task.is_some());
        thread.recall_notes(record.notes_seen);
        thread.heed_notes(group);
        thread.recall_briefing(record.is_main, &record.briefing);
        let unsent = record.unsent.clone();
        *thread.queue_mut() = Queue::kept(unsent.queue.clone(), unsent.ids.clone());
        if opener == Opener::Agent {
            thread.queue_mut().release();
        }
        let mut talk = Self {
            thread,
            draft: Draft::kept(unsent.text.clone(), unsent.citations.clone()),
            told: Vec::new(),
            folder: record.folder.clone(),
            has_symbols: false,
            pictures,
            harness: None,
            connection: None,
            conversations,
            copy: Copy::default(),
            kept_offer: None,
            halted: record.halted,
            waits: opener == Opener::User && record.standing == Standing::Waiting,
            is_fork_box: opener == Opener::Fork,
            is_due: false,
            going: None,
            asked: false,
            awaited: Awaited::default(),
            announced: Announced::starting_with(record),
            drawing: Drawing::default(),
            runs: ShownRuns::default(),
            files: Files::default(),
            in_box: Images::new(unsent.images.clone()),
            parked: Parked::default(),
            offers: Offers::default(),
            by_hand: None,
            written: Written::default(),
            searches: Searches::default(),
            inbox,
        };
        talk.read_copy();
        talk
    }

    pub fn id(&self) -> ThreadId {
        self.thread.id
    }

    pub fn folder(&self) -> &PathBuf {
        &self.folder
    }

    pub fn harness(&self) -> Option<&Harness> {
        self.harness.as_ref()
    }

    pub fn know(&mut self, names: Arc<Names>) {
        self.thread.know(names);
    }

    pub fn unsent(&self) -> Unsent {
        let queue = self.thread.queue();
        let held = self.thread.held_outside_box();
        let steered = self.thread.unsettled().map(|sent| sent.message.clone());
        let ids = self.thread.unsettled().map(|sent| Some(sent.uuid.clone()));
        let messages = held.cloned().into_iter().chain(steered);
        let ids = held.map(|_| None).into_iter().chain(ids);
        Unsent {
            text: self.unsent_text(),
            citations: self.unsent_citations().cloned().collect(),
            images: self
                .parked
                .images()
                .chain(self.in_box.kept())
                .cloned()
                .collect(),
            queue: messages.chain(queue.unsent()).collect(),
            ids: ids.chain(queue.ids()).collect(),
        }
    }

    fn tell(&mut self, told: Told) {
        self.told.push(told);
    }

    fn command(&self, command: Command) {
        if let Some(connection) = &self.connection {
            connection.send(command);
        }
    }
}
