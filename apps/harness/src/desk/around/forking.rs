use std::path::Path;

use crate::desk::{Desk, WindowName};
use crate::link::around::cited::Citing;
use crate::list::model::{first_line, title_of};
use crate::store::conversation::Save;
use crate::store::pages::PageFile;
use crate::store::threads::NewThread;
use crate::store::tree::Place;
use crate::store::{images, pages};
use crate::thread::ThreadId;
use crate::thread::citation::Draft;
use crate::thread::message::{ImageFile, Message};
use crate::thread::transcript::saving::{Changed, Collected};

fn copy_files(data: &Path, collected: &mut Collected, from: ThreadId, to: ThreadId) {
    let copy_all = |files: &mut Vec<ImageFile>| {
        let copies = files.iter().map(|file| images::copy(data, file, to));
        *files = copies.filter_map(Result::ok).collect();
    };
    for change in &mut collected.entries {
        let page = |thread| PageFile {
            thread,
            entry: change.position,
        };
        match &mut change.content {
            Changed::User(message) => copy_all(&mut message.files),
            Changed::Tool(tool) => copy_all(&mut tool.images),
            Changed::Page(_) => {
                let _ = pages::copy(data, page(from), page(to));
            }
            Changed::Grown(_) | Changed::Plan(_) => {}
        }
    }
}

impl Desk {
    pub(super) fn fork(&mut self, window: WindowName, citing: Citing) {
        let thread = ThreadId(citing.thread);
        let title = first_line(&citing.comment);
        let (Some(title), Some(citation)) = (title, self.citation(citing)) else {
            return;
        };
        let record = self.store.thread(thread).filter(|record| !record.is_main);
        let (Some(record), Some(talk)) = (record, self.talks.get(&thread)) else {
            return;
        };
        let mut cited = Draft::default();
        cited.add(citation);
        let note = format!("Forked from \u{201C}{}\u{201D}", title_of(record));
        let mut copy = talk.thread.forked(note);
        let (harness, folder) = (record.harness.clone(), record.folder.clone());
        let notes_seen = record.notes_seen;
        let mode_due = talk.thread.mode_due();
        let has_talked = !copy.sessions.is_empty();
        let fork = self.store.start_thread(NewThread {
            harness: harness.clone(),
            folder: folder.clone(),
            picked: self.present_options(thread),
            title,
            has_given_title: true,
            place: Place::Under(thread),
            first: Message::plain(&cited.message("")),
            is_task: false,
        });
        self.store.edit(fork, |record| {
            record.notes_seen = notes_seen;
            record.mode_due = mode_due;
            record.has_talked = has_talked;
        });
        copy_files(self.store.folder(), &mut copy.collected, thread, fork);
        self.store.conversations().save(Save {
            thread: fork,
            harness,
            folder,
            collected: copy.collected,
            sessions: copy.sessions,
            topics: copy.topics,
            pins: copy.pins,
            sub_agents: copy.sub_agents,
            unsent: None,
        });
        self.open_talk_for_agent(fork);
        self.open(window, fork);
    }
}
