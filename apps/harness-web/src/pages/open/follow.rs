use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

use super::Reading;
use crate::pages::pack::source::Unread;

pub const BETWEEN_LOOKS: Duration = Duration::from_millis(100);
const GONE_AFTER: Duration = Duration::from_millis(500);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stamp {
    pub size: u64,
    pub written: Option<SystemTime>,
    pub file: u64,
}

pub type Look = BTreeMap<PathBuf, Option<Stamp>>;

pub enum Found {
    Read(Box<Reading>),
    Gone,
    Refused(String),
}

pub trait World {
    fn look(&mut self) -> Look;
    fn watch(&mut self, files: BTreeSet<PathBuf>);
    fn read(&mut self) -> Result<Reading, Unread>;
    fn tell(&mut self, found: Found);
    fn wait(&mut self) -> Option<Duration>;
}

#[derive(Default)]
struct Follower {
    shown: Option<Look>,
    pending: Option<Look>,
    gone_since: Option<Duration>,
}

enum Step {
    Rest,
    Read,
    Gone,
}

impl Follower {
    fn step(&mut self, now: Duration, is_there: bool, look: &Look) -> Step {
        if !is_there {
            self.pending = None;
            let since = *self.gone_since.get_or_insert(now);
            let is_told = self.shown.is_none();
            if is_told || now.saturating_sub(since) < GONE_AFTER {
                return Step::Rest;
            }
            self.shown = None;
            return Step::Gone;
        }
        self.gone_since = None;
        if self.shown.as_ref() == Some(look) {
            self.pending = None;
            return Step::Rest;
        }
        if self.pending.as_ref() == Some(look) {
            return Step::Read;
        }
        self.pending = Some(look.clone());
        Step::Rest
    }

    fn has_shown(&mut self, before: &Look, after: Look) {
        self.pending = None;
        let known = |(file, now)| {
            let then = before.get(&file).cloned();
            (file, then.unwrap_or(now))
        };
        self.shown = Some(after.into_iter().map(known).collect());
    }
}

pub fn follow(world: &mut impl World, source: &PathBuf) {
    world.watch(BTreeSet::from([source.clone()]));
    let mut follower = Follower::default();
    let mut is_first = true;
    while let Some(now) = world.wait() {
        let before = world.look();
        let is_there = before.get(source).is_some_and(Option::is_some);
        let step = follower.step(now, is_there, &before);
        let step = if is_first && is_there {
            Step::Read
        } else if is_first {
            Step::Gone
        } else {
            step
        };
        match step {
            Step::Rest => {}
            Step::Gone => world.tell(Found::Gone),
            Step::Read => read(world, &mut follower, (source, before), is_first),
        }
        is_first = false;
    }
}

fn read(
    world: &mut impl World,
    follower: &mut Follower,
    (source, before): (&PathBuf, Look),
    is_first: bool,
) {
    let read = world.read();
    if !is_first && world.look() != before {
        follower.pending = None;
        return;
    }
    let found = match read {
        Ok(reading) => {
            let source = std::iter::once(source.clone());
            world.watch(source.chain(reading.watched.iter().cloned()).collect());
            Found::Read(Box::new(reading))
        }
        Err(Unread::Missing(_)) if !is_first => return,
        Err(Unread::Missing(_)) => Found::Gone,
        Err(why) => Found::Refused(why.to_user()),
    };
    if !matches!(found, Found::Gone) {
        follower.has_shown(&before, world.look());
    }
    world.tell(found);
}
