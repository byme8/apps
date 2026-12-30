use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

pub const BETWEEN_LOOKS: Duration = Duration::from_millis(100);
const GONE_AFTER: Duration = Duration::from_millis(500);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stamp {
    pub size: u64,
    pub written: Option<SystemTime>,
    pub file: u64,
}

pub type Look = BTreeMap<PathBuf, Option<Stamp>>;

pub enum Found<Read> {
    Read(Box<Read>),
    Gone,
    Refused(String),
}

pub enum Missed {
    Gone,
    Refused(String),
}

pub trait World {
    type Read;
    const LONGEST_UNREST: Option<Duration>;

    fn look(&mut self) -> Look;
    fn watch(&mut self, files: BTreeSet<PathBuf>);
    fn read(&mut self) -> Result<Self::Read, Missed>;
    fn beside(read: &Self::Read) -> BTreeSet<PathBuf>;
    fn tell(&mut self, found: Found<Self::Read>);
    fn wait(&mut self) -> Option<Duration>;
}

#[derive(Default)]
struct Follower {
    shown: Option<Look>,
    pending: Option<Look>,
    gone_since: Option<Duration>,
    differs_since: Option<Duration>,
    longest_unrest: Option<Duration>,
}

enum Step {
    Rest,
    Read,
    ReadAsItIs,
    Gone,
}

impl Follower {
    fn step(&mut self, now: Duration, is_there: bool, look: &Look) -> Step {
        if !is_there {
            self.pending = None;
            self.differs_since = None;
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
            self.differs_since = None;
            return Step::Rest;
        }
        let unrest = now.saturating_sub(*self.differs_since.get_or_insert(now));
        if self.longest_unrest.is_some_and(|longest| unrest >= longest) {
            return Step::ReadAsItIs;
        }
        if self.pending.as_ref() == Some(look) {
            return Step::Read;
        }
        self.pending = Some(look.clone());
        Step::Rest
    }

    fn has_shown(&mut self, before: &Look, after: Look) {
        self.pending = None;
        self.differs_since = None;
        let known = |(file, now)| {
            let then = before.get(&file).cloned();
            (file, then.unwrap_or(now))
        };
        self.shown = Some(after.into_iter().map(known).collect());
    }
}

pub fn follow<W: World>(world: &mut W, source: &PathBuf) {
    world.watch(BTreeSet::from([source.clone()]));
    let mut follower = Follower {
        longest_unrest: W::LONGEST_UNREST,
        ..Follower::default()
    };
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
            Step::ReadAsItIs => read_as_it_is(world, &mut follower, (source, before)),
        }
        is_first = false;
    }
}

fn read<W: World>(
    world: &mut W,
    follower: &mut Follower,
    (source, before): (&PathBuf, Look),
    is_first: bool,
) {
    let read = world.read();
    if !is_first && world.look() != before {
        follower.pending = None;
    } else if is_first || !matches!(read, Err(Missed::Gone)) {
        take(world, follower, (source, before), read);
    }
}

fn read_as_it_is<W: World>(
    world: &mut W,
    follower: &mut Follower,
    (source, before): (&PathBuf, Look),
) {
    let read = world.read();
    if !matches!(read, Err(Missed::Gone)) {
        take(world, follower, (source, before), read);
    }
}

fn take<W: World>(
    world: &mut W,
    follower: &mut Follower,
    (source, before): (&PathBuf, Look),
    read: Result<W::Read, Missed>,
) {
    let found = match read {
        Ok(read) => {
            let source = std::iter::once(source.clone());
            world.watch(source.chain(W::beside(&read)).collect());
            Found::Read(Box::new(read))
        }
        Err(Missed::Gone) => Found::Gone,
        Err(Missed::Refused(why)) => Found::Refused(why),
    };
    if !matches!(found, Found::Gone) {
        follower.has_shown(&before, world.look());
    }
    world.tell(found);
}
