use std::path::Path;

use crate::desk::{Desk, WindowName};
use crate::harness::level::Level;
use crate::link::around::cited::Citing;
use crate::list::model::{first_line, title_of};
use crate::store::conversation::Save;
use crate::store::pages::PageFile;
use crate::store::standing::{Origin, Task};
use crate::store::threads::NewThread;
use crate::store::tree::Place;
use crate::store::{images, pages};
use crate::thread::ThreadId;
use crate::thread::citation::Draft;
use crate::thread::message::{ImageFile, Message};
use crate::thread::opening::Picked;
use crate::thread::transcript::saving::{Changed, Collected};

pub struct Copied {
    pub title: String,
    pub place: Place,
    pub picked: Picked,
    pub mode_due: Option<Level>,
    pub first: Message,
    pub task: Option<Task>,
    pub needs_session: bool,
}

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
        let origin = Origin {
            thread,
            title: title_of(record).to_string(),
        };
        let copied = Copied {
            title,
            place: Place::Under(thread),
            picked: self.present_options(thread),
            mode_due: talk.thread.mode_due(),
            first: Message::plain(&cited.message("")),
            task: record.task.as_ref().map(|_| Task {
                after: Vec::new(),
                forked_from: Some(origin),
            }),
            needs_session: false,
        };
        if let Some(fork) = self.copy_thread(thread, copied) {
            self.open(window, fork);
        }
    }

    pub(in crate::desk) fn copy_thread(
        &mut self,
        thread: ThreadId,
        copied: Copied,
    ) -> Option<ThreadId> {
        let (record, talk) = (self.store.thread(thread)?, self.talks.get(&thread)?);
        let note = format!("Forked from \u{201C}{}\u{201D}", title_of(record));
        let mut copy = talk.thread.forked(note);
        let has_talked = !copy.sessions.is_empty();
        if copied.needs_session && !has_talked {
            return None;
        }
        let (harness, folder) = (record.harness.clone(), record.folder.clone());
        let notes_seen = record.notes_seen;
        let pictures = copied.first.images.clone();
        let fork = self.store.start_thread(NewThread {
            harness: harness.clone(),
            folder: folder.clone(),
            picked: copied.picked,
            title: copied.title,
            has_given_title: true,
            place: copied.place,
            first: copied.first,
            task: copied.task,
        });
        let data = self.store.folder();
        let moved = pictures
            .iter()
            .map(|picture| images::copy(data, picture, fork).unwrap_or_else(|_| picture.clone()));
        let moved: Vec<ImageFile> = moved.collect();
        let mut left = pictures;
        left.retain(|picture| !moved.contains(picture));
        self.store.edit(fork, |record| {
            record.notes_seen = notes_seen;
            record.mode_due = copied.mode_due;
            record.has_talked = has_talked;
            for first in &mut record.unsent.queue {
                first.images.clone_from(&moved);
            }
        });
        self.store.discard_images(&left);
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
        if self.leaving.is_none() {
            self.open_talk_for_agent(fork);
        }
        Some(fork)
    }
}
