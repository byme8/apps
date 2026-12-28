pub mod intake;
pub mod jobs;
mod refusal;

use std::path::{Path, PathBuf};

use super::{Talk, Told};
use crate::desk::note::AddedFrom;
use crate::desk::{Note, aside};
use crate::store::images;
use crate::thread::message::ImageFile;
use intake::{Added, Rules, Source, TOO_MANY, looks_like_image};
use jobs::{JobId, Jobs, Started};

const IMAGES_MAX: usize = 20;
const NOT_ADDED: &str = "The image could not be added.";

#[derive(Default)]
pub struct Images {
    kept: Vec<ImageFile>,
    problem: Option<String>,
    jobs: Jobs,
}

impl Images {
    pub fn new(kept: Vec<ImageFile>) -> Self {
        Self {
            kept,
            ..Self::default()
        }
    }

    pub fn kept(&self) -> &[ImageFile] {
        &self.kept
    }

    pub fn problem(&self) -> Option<&str> {
        self.problem.as_deref()
    }

    pub fn jobs(&self) -> &Jobs {
        &self.jobs
    }

    pub fn give_back(&mut self, files: Vec<ImageFile>) {
        self.kept.splice(0..0, files);
    }

    pub fn take(&mut self) -> Vec<ImageFile> {
        if self.jobs.is_empty() {
            self.problem = None;
        }
        std::mem::take(&mut self.kept)
    }

    fn begin(&mut self) {
        if self.jobs.is_empty() {
            self.problem = None;
        }
    }
}

struct Taken {
    mentions: Vec<String>,
    surplus: Vec<ImageFile>,
    problem: Option<String>,
}

fn put_in(images: &mut Vec<ImageFile>, added: Vec<Added>) -> Taken {
    let mut taken = Taken {
        mentions: Vec::new(),
        surplus: Vec::new(),
        problem: None,
    };
    for added in added {
        match added {
            Added::Image(file) if images.len() >= IMAGES_MAX => {
                taken.surplus.push(file);
                taken.problem = Some(TOO_MANY.to_string());
            }
            Added::Image(file) => images.push(file),
            Added::Mention(mention) => taken.mentions.push(mention),
            Added::Refused(problem) => taken.problem = Some(problem),
        }
    }
    taken
}

impl Talk {
    pub(super) fn upload_announced(&mut self, number: u32) {
        self.in_box.begin();
        self.in_box.jobs.announce(number);
    }

    pub(super) fn upload_given_up(&mut self, number: u32) {
        let given_up = self.in_box.jobs.give_up(Some(number));
        self.refuse_jobs(given_up);
    }

    pub fn let_go_uploads(&mut self) {
        let given_up = self.in_box.jobs.let_go();
        self.refuse_jobs(given_up);
    }

    fn refuse_jobs(&mut self, jobs: Vec<JobId>) {
        if jobs.is_empty() {
            return;
        }
        for job in jobs {
            self.parked.end(job, true);
        }
        self.in_box.problem = Some(NOT_ADDED.to_string());
        self.wake_for_box();
    }

    pub fn bytes_came(&mut self, number: u32, bytes: Vec<u8>) {
        self.in_box.jobs.came(number, bytes);
        self.add_next();
    }

    pub fn attach(&mut self, files: Vec<PathBuf>) {
        if files.is_empty() {
            return;
        }
        self.in_box.begin();
        let is_image = files.iter().any(|file| looks_like_image(file));
        let sources = files.into_iter().map(Source::Path).collect();
        self.in_box.jobs.read(sources, is_image);
        self.add_next();
    }

    fn add_next(&mut self) {
        let Some(Started { id, from, sources }) = self.in_box.jobs.start_next() else {
            return;
        };
        let holder = self.parked.holding(id).map(|message| &message.images);
        let taken = holder.unwrap_or(&self.in_box.kept).len();
        let data = self.pictures.folder().parent();
        let rules = Rules {
            data: data.map(Path::to_path_buf).unwrap_or_default(),
            thread: self.thread.id,
            folder: self.folder.clone(),
            agent: self.thread.agent().to_string(),
            takes_images: self.takes_images(),
            room: IMAGES_MAX.saturating_sub(taken),
        };
        let inbox = self.inbox.clone();
        aside("harness-image", move || {
            let added = rules.take_in(sources);
            let files: Vec<_> = added.iter().filter_map(Added::file).cloned().collect();
            let note = Note::Added {
                thread: rules.thread,
                source: from,
                added,
            };
            if inbox.send(note).is_err() {
                for file in files {
                    let _ = images::delete(&rules.data, &file);
                }
            }
        });
    }

    pub fn images_added(&mut self, from: AddedFrom, added: Vec<Added>) {
        let job = self.in_box.jobs.end(from);
        let holder = job.and_then(|job| self.parked.holding(job));
        let taken = match holder {
            Some(message) => {
                let taken = put_in(&mut message.images, added);
                message.mention(&taken.mentions);
                taken
            }
            None => {
                let taken = put_in(&mut self.in_box.kept, added);
                self.draft.insert(taken.mentions.join(" "));
                taken
            }
        };
        if let Some(job) = job {
            self.parked.end(job, taken.problem.is_some());
        }
        if taken.problem.is_some() {
            self.in_box.problem = taken.problem;
        }
        self.discard(taken.surplus);
        self.unsent_changed();
        self.wake_for_box();
        self.add_next();
    }

    fn wake_for_box(&mut self) {
        let is_filled = !self.unsent_text().trim().is_empty() || !self.in_box.kept.is_empty();
        if is_filled && !self.is_adding() {
            self.wake();
        }
    }

    pub(super) fn remove_image(&mut self, name: &str) {
        let kept = &mut self.in_box.kept;
        let Some(at) = kept.iter().position(|file| file.0 == name) else {
            return;
        };
        let file = kept.remove(at);
        self.in_box.problem = None;
        self.discard(vec![file]);
        self.unsent_changed();
    }

    pub(super) fn discard(&mut self, files: Vec<ImageFile>) {
        if !files.is_empty() {
            self.tell(Told::ImagesLeft(files));
        }
    }

    pub fn is_reading_in(&self) -> bool {
        self.in_box.jobs.is_running()
    }

    pub fn is_adding(&self) -> bool {
        !self.in_box.jobs.is_empty()
    }
}
