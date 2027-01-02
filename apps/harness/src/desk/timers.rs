use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use super::WindowName;
use crate::thread::ThreadId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Purpose {
    Show,
    Bodies,
    SaveTalk(ThreadId),
    SaveUnsent(ThreadId),
    GiveUpPage(ThreadId, u64),
    Idle(ThreadId),
    Compact(ThreadId),
    Sorting(ThreadId),
    Kept(ThreadId),
    Appearance,
    NoteDoing,
    Flushed(WindowName),
    QuitUnlisted,
    QuitQuestion,
    Finish,
    Details,
    Limits,
    Facts,
    Guests,
    PairingCode,
    SaveSharing,
}

impl Purpose {
    fn thread(self) -> Option<ThreadId> {
        match self {
            Self::SaveTalk(thread)
            | Self::SaveUnsent(thread)
            | Self::GiveUpPage(thread, _)
            | Self::Idle(thread)
            | Self::Kept(thread)
            | Self::Compact(thread) => Some(thread),
            Self::Show
            | Self::Sorting(_)
            | Self::Bodies
            | Self::Appearance
            | Self::NoteDoing
            | Self::Flushed(_)
            | Self::QuitUnlisted
            | Self::QuitQuestion
            | Self::Finish
            | Self::Details
            | Self::Limits
            | Self::Facts
            | Self::Guests
            | Self::PairingCode
            | Self::SaveSharing => None,
        }
    }
}

#[derive(Default)]
pub struct Timers(BTreeMap<Purpose, Instant>);

impl Timers {
    pub fn set(&mut self, purpose: Purpose, after: Duration) {
        self.0.insert(purpose, Instant::now() + after);
    }

    pub fn set_once(&mut self, purpose: Purpose, after: Duration) {
        let at = Instant::now() + after;
        self.0.entry(purpose).or_insert(at);
    }

    pub fn clear(&mut self, purpose: Purpose) {
        self.0.remove(&purpose);
    }

    pub fn forget(&mut self, thread: ThreadId) {
        self.0.retain(|purpose, _| purpose.thread() != Some(thread));
    }

    pub fn next(&self) -> Option<Instant> {
        self.0.values().min().copied()
    }

    pub fn due(&mut self) -> Vec<Purpose> {
        let now = Instant::now();
        let due = self.0.iter().filter(|(_, at)| **at <= now);
        let due: Vec<Purpose> = due.map(|(purpose, _)| *purpose).collect();
        for purpose in &due {
            self.0.remove(purpose);
        }
        due
    }

    #[cfg(test)]
    pub fn wait_of(&self, purpose: Purpose) -> Option<Duration> {
        let at = self.0.get(&purpose)?;
        Some(at.saturating_duration_since(Instant::now()))
    }

    #[cfg(test)]
    pub fn has(&self, purpose: Purpose) -> bool {
        self.0.contains_key(&purpose)
    }
}
