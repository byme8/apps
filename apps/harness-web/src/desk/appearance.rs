use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use app_base::appearance::{self as shared, capture_override, default_path, load, save, stamp};

use super::Desk;
use super::timers::Purpose;
use crate::link::beside::settings::Theme;
use crate::link::change::Appearance;

const POLL: Duration = Duration::from_secs(1);

type Stamp = Option<(SystemTime, u64)>;

#[derive(Default)]
pub struct Follower {
    file: Option<PathBuf>,
    forced: Option<Appearance>,
    seen: Option<Stamp>,
    now: Option<Appearance>,
    problem: Option<String>,
}

fn drawn(appearance: shared::Appearance) -> Appearance {
    match appearance {
        shared::Appearance::System => Appearance::System,
        shared::Appearance::Light => Appearance::Light,
        shared::Appearance::Dark => Appearance::Dark,
    }
}

fn written(appearance: Appearance) -> shared::Appearance {
    match appearance {
        Appearance::System => shared::Appearance::System,
        Appearance::Light => shared::Appearance::Light,
        Appearance::Dark => shared::Appearance::Dark,
    }
}

impl Follower {
    pub fn of_every_app() -> Self {
        Self::of(default_path(), capture_override().map(drawn))
    }

    pub fn of(file: Option<PathBuf>, forced: Option<Appearance>) -> Self {
        Self {
            file,
            forced,
            ..Self::default()
        }
    }

    pub fn appearance(&self) -> Appearance {
        self.now.unwrap_or_default()
    }

    pub fn theme(&self) -> Theme {
        Theme {
            chosen: self.appearance(),
            is_forced: self.forced.is_some(),
            problem: self.problem.clone(),
        }
    }

    fn changed(&mut self) -> Option<Appearance> {
        let file = self.file.as_ref()?;
        let now = stamp(file).ok()?;
        if self.seen == Some(now) {
            return None;
        }
        let saved = load(file).ok()?;
        self.seen = Some(now);
        self.problem = None;
        Some(drawn(saved))
    }

    fn keep(&mut self, chosen: Appearance) {
        let file = self.file.as_ref().filter(|_| self.forced.is_none());
        let saved = file.map_or(Ok(()), |file| save(file, written(chosen)));
        self.problem = saved.err().map(|e| format!("Theme not saved: {e}"));
    }
}

impl Desk {
    pub(super) fn follow_appearance(&mut self) {
        if self.follower.forced.is_none() {
            self.timers.set(Purpose::Appearance, POLL);
        }
        let now = self.follower.forced.or_else(|| self.follower.changed());
        if let Some(now) = now {
            self.wear(now);
        }
    }

    pub(super) fn choose_appearance(&mut self, chosen: Appearance) {
        self.follower.keep(chosen);
        self.wear(chosen);
    }

    fn wear(&mut self, appearance: Appearance) {
        if self.follower.now != Some(appearance) {
            self.follower.now = Some(appearance);
            self.host.wear(appearance);
        }
    }
}
