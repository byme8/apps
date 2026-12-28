use std::collections::VecDeque;

use crate::store::conversation::{Offered, Save};
use crate::store::list::change::ListChange;
use crate::thread::ThreadId;
use crate::thread::message::ImageFile;

pub enum Work {
    List(ListChange),
    Save(Save),
    Offer(Offered),
    Remove {
        thread: ThreadId,
        files: Vec<ImageFile>,
    },
    Discard(Vec<ImageFile>),
}

#[derive(Default)]
pub struct Queue {
    waiting: VecDeque<Work>,
}

impl Queue {
    pub fn push(&mut self, work: Work) {
        match (self.waiting.back_mut(), work) {
            (Some(Work::List(last)), Work::List(newer)) => last.merge(newer),
            (_, Work::Offer(offered)) => {
                self.waiting.retain(|work| match work {
                    Work::Offer(old) => {
                        old.harness != offered.harness || old.folder != offered.folder
                    }
                    _ => true,
                });
                self.waiting.push_back(Work::Offer(offered));
            }
            (_, work) => self.waiting.push_back(work),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.waiting.is_empty()
    }

    pub fn first(&mut self) -> Option<&mut Work> {
        self.waiting.front_mut()
    }

    pub fn is_done(&mut self) {
        self.waiting.pop_front();
    }

    pub fn take_out(&mut self, thread: ThreadId) -> Vec<ImageFile> {
        let mut files = Vec::new();
        self.waiting.retain_mut(|work| match work {
            Work::Save(save) if save.thread == thread => {
                files.extend(save.files().cloned());
                false
            }
            Work::List(change) => {
                files.extend(change.take_out(thread));
                !change.is_empty()
            }
            _ => true,
        });
        files
    }

    pub fn saves_of(&self, thread: ThreadId) -> impl Iterator<Item = &Save> {
        self.waiting.iter().filter_map(move |work| match work {
            Work::Save(save) if save.thread == thread => Some(save),
            _ => None,
        })
    }

    pub fn offers(&self) -> impl DoubleEndedIterator<Item = &Offered> + Clone {
        self.waiting.iter().filter_map(|work| match work {
            Work::Offer(offered) => Some(offered),
            _ => None,
        })
    }

    pub fn shows(&self, file: &ImageFile) -> bool {
        self.waiting.iter().any(|work| match work {
            Work::Save(save) => save.files().any(|shown| shown == file),
            Work::List(change) => change.shows(file),
            Work::Offer(_) | Work::Remove { .. } | Work::Discard(_) => false,
        })
    }
}
