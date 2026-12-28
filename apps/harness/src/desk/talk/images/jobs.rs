use super::intake::Source;
use crate::desk::note::AddedFrom;

pub type JobId = u64;

enum Step {
    Announced,
    Ready(Vec<Source>),
    Running,
}

struct Job {
    id: JobId,
    from: AddedFrom,
    step: Step,
    is_image: bool,
    is_counted: bool,
}

#[derive(Default)]
pub struct Jobs {
    list: Vec<Job>,
    counted: JobId,
    announced: u32,
}

pub struct Started {
    pub id: JobId,
    pub from: AddedFrom,
    pub sources: Vec<Source>,
}

impl Jobs {
    fn push(&mut self, from: AddedFrom, step: Step, is_image: bool) {
        self.counted += 1;
        self.list.push(Job {
            id: self.counted,
            from,
            step,
            is_image,
            is_counted: true,
        });
    }

    pub fn announce(&mut self, number: u32) -> bool {
        let is_new = number > self.announced;
        if is_new {
            self.announced = number;
            self.push(AddedFrom::Upload(number), Step::Announced, true);
        }
        is_new
    }

    pub fn read(&mut self, sources: Vec<Source>, is_image: bool) {
        self.push(AddedFrom::Files, Step::Ready(sources), is_image);
    }

    pub fn came(&mut self, number: u32, bytes: Vec<u8>) {
        let from = AddedFrom::Upload(number);
        let mut list = self.list.iter_mut();
        let awaited = list.find(|job| job.from == from && matches!(job.step, Step::Announced));
        if let Some(job) = awaited {
            job.step = Step::Ready(vec![Source::Bytes(bytes)]);
        }
    }

    pub fn start_next(&mut self) -> Option<Started> {
        if self.is_running() {
            return None;
        }
        self.list.iter_mut().find_map(|job| {
            if !matches!(job.step, Step::Ready(_)) {
                return None;
            }
            match std::mem::replace(&mut job.step, Step::Running) {
                Step::Ready(sources) => Some(Started {
                    id: job.id,
                    from: job.from,
                    sources,
                }),
                Step::Announced | Step::Running => None,
            }
        })
    }

    pub fn is_running(&self) -> bool {
        let mut list = self.list.iter();
        list.any(|job| matches!(job.step, Step::Running))
    }

    pub fn end(&mut self, from: AddedFrom) -> Option<JobId> {
        let is_it = |job: &Job| job.from == from && matches!(job.step, Step::Running);
        let at = self.list.iter().position(is_it)?;
        Some(self.list.remove(at).id)
    }

    pub fn give_up(&mut self, number: Option<u32>) -> Vec<JobId> {
        let is_given_up = |job: &Job| {
            let is_named = number.is_none_or(|number| job.from == AddedFrom::Upload(number));
            is_named && matches!(job.step, Step::Announced)
        };
        let given_up = self.list.iter().filter(|job| is_given_up(job));
        let given_up = given_up.map(|job| job.id).collect();
        self.list.retain(|job| !is_given_up(job));
        given_up
    }

    pub fn let_go(&mut self) -> Vec<JobId> {
        for job in &mut self.list {
            job.is_counted = false;
        }
        self.give_up(None)
    }

    pub fn settled(&self) -> u32 {
        let counted = self.list.iter().filter(|job| job.is_counted);
        let open = counted.filter_map(|job| match job.from {
            AddedFrom::Upload(number) => Some(number),
            AddedFrom::Files => None,
        });
        open.min().map_or(self.announced, |first| first - 1)
    }

    pub fn ids(&self) -> impl Iterator<Item = JobId> {
        self.list.iter().map(|job| job.id)
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn adds_image(&self) -> bool {
        self.list.iter().any(|job| job.is_image)
    }
}
