use rust_database::Snapshot;

use super::queue::Work;
use super::{Storage, Worker};
use crate::store::conversation::{self, is_hopeless};
use crate::store::images;
use crate::store::list::entities::StoredThread;
use crate::store::list::{unsent, write};
use crate::store::removal;
use crate::store::trouble::Unsaved;
use crate::thread::ThreadId;
use crate::thread::message::ImageFile;

fn shows(view: &Snapshot, file: &ImageFile) -> rust_database::Result<bool> {
    if conversation::shows_picture(view, &file.0)? {
        return Ok(true);
    }
    let Some(thread) = images::thread_of(file) else {
        return Ok(false);
    };
    let found: write::Found<StoredThread> = write::row(view, thread)?;
    let Some((_, row)) = found else {
        return Ok(false);
    };
    let unsent = unsent::read(view, thread, &row.unsent)?;
    Ok(unsent.is_none_or(|unsent| unsent.all_images().any(|image| image == file)))
}

impl Worker {
    pub(super) fn open_again(&mut self) -> Result<(), String> {
        if matches!(self.storage, Storage::Shut(_)) {
            self.storage = Storage::Open(conversation::reopen(&self.folder)?);
        }
        Ok(())
    }

    pub(super) fn write_first(&mut self) -> Result<(), String> {
        self.open_again()?;
        let written = self.write_next();
        if let Storage::Open(open) = &self.storage {
            let tally = open.tally.take();
            if tally.records > 0 {
                self.upkeep.wrote(tally);
                self.upkeep.is_used();
            }
        }
        written.map_err(|e| e.to_string())
    }

    fn write_next(&mut self) -> rust_database::Result<()> {
        let Storage::Open(open) = &self.storage else {
            return Ok(());
        };
        let trouble = &self.trouble;
        match self.queue.first() {
            None => return Ok(()),
            Some(Work::List(change)) => {
                let changed = change.threads.iter().map(|change| change.record.id);
                let threads: Vec<ThreadId> = changed.collect();
                match write::write(open, change) {
                    Err(e) if is_hopeless(&e.to_string()) => {
                        write::write_each(open, change, |what, why| {
                            trouble.notice(format!("{what} was not saved: {why}."));
                        })?;
                    }
                    written => written?,
                }
                self.stored.extend(threads);
            }
            Some(Work::Save(save)) => {
                let thread = save.thread;
                match conversation::write(open, save) {
                    Err(e) if is_hopeless(&e.to_string()) => {
                        conversation::write_each(open, save, |what, why| {
                            trouble.not_saved(Unsaved {
                                thread,
                                what: what.to_string(),
                                why,
                            });
                        })?;
                    }
                    written => written?,
                }
                self.stored.insert(thread);
            }
            Some(Work::Offer(offered)) => match conversation::keep_offer(open, offered) {
                Err(e) if is_hopeless(&e.to_string()) => {}
                written => written?,
            },
            Some(Work::Remove { thread, files }) => {
                if removal::mark(open, thread.0, files)? {
                    self.erasing.add(*thread);
                    self.upkeep.removed();
                } else {
                    let files = std::mem::take(files);
                    self.delete(&files);
                }
            }
            Some(Work::Discard(files)) => {
                let view = open.view()?;
                let files = std::mem::take(files);
                let gone = files.into_iter().filter(|file| {
                    let is_shown = shows(&view, file).unwrap_or(true);
                    !is_shown && !self.queue.shows(file)
                });
                let gone: Vec<ImageFile> = gone.collect();
                self.delete(&gone);
            }
        }
        self.queue.is_done();
        Ok(())
    }
}
