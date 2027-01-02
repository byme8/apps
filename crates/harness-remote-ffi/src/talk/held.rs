use std::collections::{BTreeSet, HashSet};

use harness_remote::wire::{Entry, Picture, RowChange};

use super::{TalkEntry, TalkNews, TalkStanding};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Awaits {
    Picture,
    Earlier,
    #[default]
    Nothing,
}

#[derive(Default)]
pub struct Held {
    picture: Option<Picture>,
    unproven: Vec<Entry>,
    awaits: Awaits,
    wants_older: bool,
}

pub struct Heard {
    pub news: TalkNews,
    pub older: Option<u64>,
}

fn first_key(picture: &Picture) -> Option<u64> {
    picture.entries.first().map(|entry| entry.key)
}

fn entry_at(picture: &Picture, key: u64) -> Option<&Entry> {
    let at = picture.entries.binary_search_by_key(&key, |one| one.key);
    at.ok().map(|at| &picture.entries[at])
}

impl Held {
    pub fn opened(&mut self) {
        self.awaits = Awaits::Picture;
    }

    pub fn closed(&mut self) {
        self.awaits = Awaits::Nothing;
        self.wants_older = false;
    }

    pub fn wish_older(&mut self) -> Option<u64> {
        let is_proving = self.awaits == Awaits::Earlier && !self.unproven.is_empty();
        if self.awaits == Awaits::Picture || is_proving {
            self.wants_older = true;
        }
        if self.awaits == Awaits::Nothing {
            self.ask()
        } else {
            None
        }
    }

    pub fn not_sent(&mut self) {
        self.awaits = Awaits::Nothing;
    }

    pub fn picture(&mut self, picture: Picture) -> Heard {
        let before = self.picture.take().map(|held| held.entries);
        let mut kept = std::mem::take(&mut self.unproven);
        kept.extend(before.into_iter().flatten());
        let first = first_key(&picture).filter(|_| picture.has_earlier);
        kept.retain(|entry| first.is_some_and(|first| entry.key < first));

        let was_asked = self.awaits == Awaits::Earlier || self.wants_older;
        let asks = was_asked || !kept.is_empty();
        let news = TalkNews {
            thread: picture.thread,
            is_whole: true,
            entries: kept
                .iter()
                .chain(&picture.entries)
                .map(TalkEntry::from)
                .collect(),
            gone: Vec::new(),
            standing: Some(TalkStanding::from(&picture.standing)),
            has_earlier: picture.has_earlier,
        };
        self.wants_older = was_asked && !kept.is_empty();
        self.unproven = kept;
        self.picture = Some(picture);
        self.awaits = Awaits::Nothing;
        Heard {
            news,
            older: if asks { self.ask() } else { None },
        }
    }

    pub fn earlier(&mut self, entries: Vec<Entry>, has_earlier: bool) -> Option<Heard> {
        let picture = self.picture.as_mut()?;
        let is_end = entries.is_empty() || !has_earlier;
        let shown = entries.iter().map(TalkEntry::from).collect();
        picture.earlier(entries, has_earlier);

        let first = first_key(picture).filter(|_| !is_end);
        let (kept, proven): (Vec<_>, Vec<_>) = std::mem::take(&mut self.unproven)
            .into_iter()
            .partition(|entry| first.is_some_and(|first| entry.key < first));
        let gone = proven.iter().map(|entry| entry.key);
        let gone = gone.filter(|key| entry_at(picture, *key).is_none());
        let news = TalkNews {
            thread: picture.thread,
            is_whole: false,
            entries: shown,
            gone: gone.collect(),
            standing: None,
            has_earlier,
        };
        self.unproven = kept;
        self.awaits = Awaits::Nothing;
        let asks = if self.unproven.is_empty() {
            std::mem::take(&mut self.wants_older)
        } else {
            true
        };
        Some(Heard {
            news,
            older: if asks { self.ask() } else { None },
        })
    }

    pub fn changed(&mut self, changes: Vec<RowChange>) -> Option<Heard> {
        let picture = self.picture.as_mut()?;
        let mut touched = BTreeSet::new();
        let mut gone = Vec::new();
        let mut has_standing = false;
        for change in changes {
            match &change {
                RowChange::Entry { entry } => {
                    touched.insert(entry.key);
                }
                RowChange::Grew { key, .. } => {
                    touched.insert(*key);
                }
                RowChange::Order { keys } => {
                    let kept: HashSet<u64> = keys.iter().copied().collect();
                    let held = picture.entries.iter().map(|entry| entry.key);
                    gone.extend(held.filter(|key| !kept.contains(key)));
                }
                RowChange::Standing { .. } => has_standing = true,
                RowChange::Unknown => {}
            }
            picture.change(change);
        }
        gone.retain(|key| entry_at(picture, *key).is_none());
        let entries = touched.iter().filter_map(|key| entry_at(picture, *key));
        let news = TalkNews {
            thread: picture.thread,
            is_whole: false,
            entries: entries.map(TalkEntry::from).collect(),
            gone,
            standing: has_standing.then(|| TalkStanding::from(&picture.standing)),
            has_earlier: picture.has_earlier,
        };
        let is_news = has_standing || !news.entries.is_empty() || !news.gone.is_empty();
        is_news.then_some(Heard { news, older: None })
    }

    fn ask(&mut self) -> Option<u64> {
        let picture = self.picture.as_ref().filter(|held| held.has_earlier)?;
        let first = first_key(picture)?;
        self.awaits = Awaits::Earlier;
        Some(first)
    }
}
