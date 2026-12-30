use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, SystemTime};

use crate::pages::open::Reading;
use crate::pages::open::follow::{BETWEEN_LOOKS, Found, Look, Missed, Stamp, World, follow};
use crate::pages::open::live::Live;
use crate::pages::pack::source::Unread;
use crate::pages::serve::Shelf;

const PAGE: &str = "/work/page.html";
const PICTURE: &str = "/work/a.png";

type Act = fn(&mut Disk);

#[derive(Default)]
struct Disk {
    files: BTreeMap<PathBuf, u64>,
    watched: BTreeSet<PathBuf>,
    turns: VecDeque<Act>,
    now: Duration,
    on_read: Option<Act>,
    told: Vec<(u128, String)>,
}

fn stamp(size: u64) -> Stamp {
    Stamp {
        size,
        written: Some(SystemTime::UNIX_EPOCH),
        file: 1,
    }
}

impl Disk {
    fn set(&mut self, file: &str, size: u64) {
        self.files.insert(file.into(), size);
    }

    fn gone(&mut self, file: &str) {
        self.files.remove(&PathBuf::from(file));
    }

    fn size(&self) -> Option<u64> {
        self.files.get(&PathBuf::from(PAGE)).copied()
    }
}

impl World for Disk {
    type Read = Reading;
    const LONGEST_UNREST: Option<Duration> = None;

    fn look(&mut self) -> Look {
        let files = self.watched.iter();
        files
            .map(|file| (file.clone(), self.files.get(file).copied().map(stamp)))
            .collect()
    }

    fn watch(&mut self, files: BTreeSet<PathBuf>) {
        self.watched = files;
    }

    fn read(&mut self) -> Result<Reading, Missed> {
        let size = self.size();
        if let Some(act) = self.on_read.take() {
            act(self);
        }
        let Some(size) = size else {
            return Err(Missed::Gone);
        };
        if size > 100 {
            return Err(Unread::TooBig.into());
        }
        Ok(Reading {
            live: Live {
                place: Shelf::with_addresses("").place(),
                roots: Vec::new(),
                open: None,
                named: BTreeSet::new(),
                document: PAGE.into(),
                html: size.to_string(),
                is_closed: AtomicBool::new(false),
            },
            is_changed: false,
            watched: BTreeSet::from([PICTURE.into()]),
        })
    }

    fn beside(read: &Reading) -> BTreeSet<PathBuf> {
        read.watched.clone()
    }

    fn tell(&mut self, found: Found<Reading>) {
        let what = match found {
            Found::Read(reading) => reading.live.html,
            Found::Gone => "gone".into(),
            Found::Refused(why) => why,
        };
        self.told.push((self.now.as_millis(), what));
    }

    fn wait(&mut self) -> Option<Duration> {
        let turn = self.turns.pop_front()?;
        turn(self);
        self.now += BETWEEN_LOOKS;
        Some(self.now)
    }
}

fn told(turns: &[Act]) -> Vec<(u128, String)> {
    let mut disk = Disk {
        turns: turns.iter().copied().collect(),
        ..Disk::default()
    };
    follow(&mut disk, &PAGE.into());
    disk.told
}

fn says(told: &[(u128, String)]) -> Vec<(u128, &str)> {
    told.iter().map(|(at, what)| (*at, &**what)).collect()
}

const REST: Act = |_| {};
const ONE: Act = |disk| disk.set(PAGE, 1);
const GONE: Act = |disk| disk.gone(PAGE);

#[test]
fn a_file_that_grows_is_read_when_it_is_still() {
    let told = told(&[
        ONE,
        REST,
        |disk| disk.set(PAGE, 2),
        |disk| disk.set(PAGE, 3),
        |disk| disk.set(PAGE, 4),
        REST,
        REST,
        REST,
    ]);
    assert_eq!(says(&told), [(100, "1"), (600, "4")]);
}

#[test]
fn a_file_that_is_away_for_a_moment_is_not_gone() {
    let told = told(&[ONE, GONE, REST, |disk| disk.set(PAGE, 2), REST, REST]);
    assert_eq!(says(&told), [(100, "1"), (500, "2")]);
}

#[test]
fn a_file_that_stays_away_is_gone_once_and_may_come_back() {
    let told = told(&[
        ONE, GONE, REST, REST, REST, REST, REST, REST, REST, ONE, REST, REST,
    ]);
    assert_eq!(says(&told), [(100, "1"), (700, "gone"), (1100, "1")]);
}

#[test]
fn a_file_that_changes_while_it_is_read_is_read_again() {
    let told = told(&[
        ONE,
        |disk| {
            disk.set(PAGE, 2);
            disk.on_read = Some(|disk| disk.set(PAGE, 3));
        },
        REST,
        REST,
        REST,
        REST,
    ]);
    assert_eq!(says(&told), [(100, "1"), (500, "3")]);
}

#[test]
fn a_file_that_changes_during_the_first_look_is_shown_and_followed() {
    let told = told(&[
        |disk| {
            disk.set(PAGE, 1);
            disk.on_read = Some(|disk| disk.set(PAGE, 2));
        },
        REST,
        REST,
        REST,
    ]);
    assert_eq!(says(&told), [(100, "1"), (300, "2")]);
}

#[test]
fn a_file_beside_the_page_is_followed_too() {
    let told = told(&[
        ONE,
        REST,
        |disk| disk.set(PICTURE, 1),
        REST,
        REST,
        |disk| disk.gone(PICTURE),
        REST,
    ]);
    assert_eq!(says(&told), [(100, "1"), (400, "1"), (700, "1")]);
}

#[test]
fn a_file_that_is_not_there_or_refused_is_still_followed() {
    let told = told(&[REST, REST, |disk| disk.set(PAGE, 101), REST, ONE, REST]);
    let told = says(&told);
    assert_eq!(told[0], (100, "gone"));
    assert_eq!(told[1], (400, "The page is bigger than 10 MB."));
    assert_eq!(told[2..], [(600, "1")]);
}
