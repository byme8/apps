use super::run::{Run, SubAgents};
use super::{SubAgent, now};
use crate::thread::transcript::{Content, Entry, Transcript};

#[derive(Clone)]
pub struct KeptRun {
    pub about: SubAgent,
    pub harness: String,
    pub entries: Vec<Content>,
}

impl From<KeptRun> for Run {
    fn from(kept: KeptRun) -> Self {
        let KeptRun {
            about,
            harness,
            entries,
        } = kept;
        let entries = (1..).zip(entries);
        let entries = entries.map(|(at, content)| Entry::kept(at, &harness, content));
        let (mut transcript, _) = Transcript::kept(0, entries.collect());
        let harness = harness.into();
        transcript.speak_for(&harness);
        let is_unsaved = transcript.has_unsaved();
        Self {
            about,
            harness,
            transcript,
            is_unsaved,
        }
    }
}

impl Run {
    fn is_due(&self) -> bool {
        self.is_unsaved && !self.about.is_working()
    }

    fn collect(&mut self) -> KeptRun {
        self.is_unsaved = false;
        self.copied()
    }

    fn copied(&self) -> KeptRun {
        let entries = self.entries().iter();
        KeptRun {
            about: self.about.clone(),
            harness: self.harness.to_string(),
            entries: entries.map(|entry| entry.content.clone()).collect(),
        }
    }
}

impl SubAgents {
    pub fn show(&mut self, kept: Vec<KeptRun>) {
        for run in kept {
            let id = run.about.id.clone();
            self.runs.entry(id).or_insert_with(|| run.into());
        }
        self.relist();
    }

    pub fn has_unsaved(&self) -> bool {
        self.runs.values().any(Run::is_due)
    }

    pub fn collect(&mut self) -> Vec<KeptRun> {
        let due = self.runs.values_mut().filter(|run| run.is_due());
        due.map(Run::collect).collect()
    }

    pub fn copied(&self) -> Vec<KeptRun> {
        let at = now();
        let runs = self.runs.values().map(Run::copied);
        let stopped = runs.map(|run| KeptRun {
            about: run.about.clone().stopped(at),
            ..run
        });
        stopped.collect()
    }

    pub(super) fn stop_unlisted(&mut self, listed: &[SubAgent]) {
        let at = now();
        for run in self.runs.values_mut() {
            if !listed.iter().any(|agent| agent.id == run.about.id) {
                run.tell(run.about.clone().stopped(at));
            }
        }
    }
}
