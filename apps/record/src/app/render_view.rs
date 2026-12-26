use std::sync::Arc;

use super::render_cache::{Sound, State};
use super::{App, Loaded, Source};
use crate::project::Track;

pub enum Processing {
    Waiting,
    Denoising(u32),
}

pub struct Shown {
    pub loaded: Option<Arc<Loaded>>,
    pub processing: Option<Processing>,
    pub original: bool,
    pub failed: Option<String>,
}

impl App {
    pub(super) fn sound(&self, track: &Track) -> Option<Sound> {
        let source = || Sound::Source(self.project.resolve(&track.source));
        if self.originals.contains(&track.id) {
            return Some(source());
        }
        let Some(id) = self.renders.wanted.get(&track.id) else {
            return Some(source());
        };
        match self.renders.item(*id).map(|item| &item.state) {
            Some(State::Ready(_)) => Some(Sound::Render(*id)),
            Some(State::Failed(_)) => Some(source()),
            _ => self
                .renders
                .shown
                .get(&track.id)
                .copied()
                .map(Sound::Render),
        }
    }

    pub fn shown(&self, track: &Track) -> Shown {
        let source = match self.source(track) {
            Some(Source::Ready(loaded)) => Some(loaded.clone()),
            _ => None,
        };
        let wanted = self.renders.wanted.get(&track.id);
        let item = wanted.and_then(|id| self.renders.item(*id));
        let render = match self.sound(track) {
            Some(Sound::Render(id)) => self.renders.loaded(id).cloned(),
            _ => None,
        };
        let processing = item
            .filter(|item| source.is_some() && matches!(item.state, State::Queued | State::Running))
            .map(|item| match self.renders.denoising(&item.key) {
                Some(percent) => Processing::Denoising(percent),
                None => Processing::Waiting,
            });
        let failed = match item.map(|item| &item.state) {
            Some(State::Failed(reason)) => Some(reason.clone()),
            _ => None,
        };
        let failed = self.flow_problem(track).or(failed).map(|reason| {
            if render.is_some() {
                reason
            } else {
                format!("Plays its original sound: {reason}")
            }
        });
        Shown {
            processing,
            original: wanted.is_some() && render.is_none(),
            failed,
            loaded: render.or(source),
        }
    }
}
