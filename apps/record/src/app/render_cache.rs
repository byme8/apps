use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use gpui::Task;

use super::Loaded;
use crate::audio::Pcm;
use crate::flow::key::RenderKey;
use crate::flow::render::Control;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Sound {
    Source(PathBuf),
    Render(u64),
}

pub enum State {
    Queued,
    Running,
    Ready(Arc<Loaded>),
    Failed(String),
}

pub struct Render {
    pub id: u64,
    pub key: RenderKey,
    pub state: State,
}

#[derive(Clone)]
pub enum Job {
    Denoise(RenderKey),
    Render(u64),
}

pub struct Running {
    pub job: Job,
    pub control: Arc<Control>,
    pub tracks: Vec<u64>,
    pub is_short: bool,
}

pub struct Model {
    pub key: RenderKey,
    pub pcm: Arc<Pcm>,
    pub wanted_at: u64,
}

#[derive(Default)]
pub struct Renders {
    next_id: u64,
    pub items: Vec<Render>,
    pub wanted: HashMap<u64, u64>,
    pub shown: HashMap<u64, u64>,
    pub edited: Vec<u64>,
    pub settled: bool,
    pub timer: Option<Task<()>>,
    pub running: Option<Running>,
    pub models: Vec<Model>,
    pub turn: u64,
}

impl Renders {
    pub fn claim(&mut self, key: RenderKey) -> u64 {
        if let Some(item) = self.items.iter().find(|item| item.key == key) {
            return item.id;
        }
        let id = self.next_id;
        self.next_id += 1;
        self.items.push(Render {
            id,
            key,
            state: State::Queued,
        });
        id
    }

    pub fn item(&self, id: u64) -> Option<&Render> {
        self.items.iter().find(|item| item.id == id)
    }

    pub fn item_mut(&mut self, id: u64) -> Option<&mut Render> {
        self.items.iter_mut().find(|item| item.id == id)
    }

    pub fn state_of(&self, key: &RenderKey) -> Option<&State> {
        let item = self.items.iter().find(|item| item.key == *key)?;
        Some(&item.state)
    }

    pub fn loaded(&self, id: u64) -> Option<&Arc<Loaded>> {
        match &self.item(id)?.state {
            State::Ready(loaded) => Some(loaded),
            _ => None,
        }
    }

    pub fn busy(&self) -> bool {
        self.running.is_some()
    }

    pub fn ready(&self) -> impl Iterator<Item = (u64, &Arc<Loaded>)> {
        self.items.iter().filter_map(|item| match &item.state {
            State::Ready(loaded) => Some((item.id, loaded)),
            _ => None,
        })
    }

    pub fn carry_shown(&mut self, from: u64, to: u64) {
        if let Some(&id) = self.shown.get(&from) {
            self.shown.insert(to, id);
        }
    }

    pub fn show_and_drop(&mut self, sources: &[PathBuf]) {
        for (track, id) in &self.wanted {
            match self.item(*id).map(|item| &item.state) {
                Some(State::Ready(_)) => {
                    self.shown.insert(*track, *id);
                }
                Some(State::Failed(_)) => {
                    self.shown.remove(track);
                }
                _ => {}
            }
        }
        self.shown
            .retain(|track, _| self.wanted.contains_key(track));
        let used: Vec<u64> = self
            .wanted
            .values()
            .chain(self.shown.values())
            .copied()
            .chain(self.superseded())
            .collect();
        self.items.retain(|item| used.contains(&item.id));
        self.drop_models(sources);
        self.cancel_dropped();
    }

    fn superseded(&self) -> Option<u64> {
        let running = self.running.as_ref().filter(|r| r.is_short)?;
        match running.job {
            Job::Render(id) if !self.waiting(running).is_empty() => Some(id),
            _ => None,
        }
    }

    pub fn waiting(&self, running: &Running) -> Vec<u64> {
        let Job::Render(id) = running.job else {
            return Vec::new();
        };
        let Some(item) = self.item(id) else {
            return Vec::new();
        };
        let is_waiting = |track: &u64| {
            let next = self.wanted.get(track).and_then(|id| self.item(*id));
            next.is_some_and(|next| {
                next.key.source == item.key.source
                    && matches!(next.state, State::Queued | State::Running)
            })
        };
        running.tracks.iter().copied().filter(is_waiting).collect()
    }

    pub fn cancel_dropped(&self) {
        let Some(running) = &self.running else {
            return;
        };
        let is_needed = match &running.job {
            Job::Denoise(key) => self.wanted_models().contains(key),
            Job::Render(id) => self.item(*id).is_some(),
        };
        if !is_needed {
            running.control.cancel();
        }
    }

    pub fn clear(&mut self) {
        *self = Self {
            next_id: self.next_id,
            running: self.running.take(),
            ..Self::default()
        };
        self.cancel_dropped();
    }
}
