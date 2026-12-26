use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::App;
use super::render_cache::{Job, Model, Render, Renders, Running, Sound};
use crate::audio::Pcm;
use crate::flow::key::RenderKey;

impl Renders {
    fn keys_mut(&mut self) -> impl Iterator<Item = &mut RenderKey> {
        let running = match &mut self.running {
            Some(Running {
                job: Job::Denoise(key),
                ..
            }) => Some(key),
            _ => None,
        };
        self.items
            .iter_mut()
            .map(|item| &mut item.key)
            .chain(self.models.iter_mut().map(|model| &mut model.key))
            .chain(running)
    }

    fn forget_models(&mut self, path: &Path) {
        self.models.retain(|model| model.key.source != path);
        if let Some(running) = &self.running
            && matches!(&running.job, Job::Denoise(key) if key.source == path)
        {
            running.control.cancel();
        }
    }

    pub fn wanted_models(&self) -> Vec<RenderKey> {
        self.wanted
            .values()
            .filter_map(|id| self.item(*id))
            .flat_map(|item| item.key.model_keys())
            .collect()
    }

    pub fn drop_models(&mut self, sources: &[PathBuf]) {
        self.turn += 1;
        let wanted = self.wanted_models();
        for model in &mut self.models {
            if wanted.contains(&model.key) {
                model.wanted_at = self.turn;
            }
        }
        let mut spare_at: HashMap<PathBuf, u64> = HashMap::new();
        for model in self.models.iter().filter(|m| m.wanted_at != self.turn) {
            let newest = spare_at.entry(model.key.source.clone()).or_default();
            *newest = model.wanted_at.max(*newest);
        }
        self.models.retain(|model| {
            model.wanted_at == self.turn
                || (sources.contains(&model.key.source)
                    && spare_at.get(&model.key.source) == Some(&model.wanted_at))
        });
    }

    pub fn keep_model(&mut self, key: RenderKey, pcm: Arc<Pcm>) {
        self.models.push(Model {
            key,
            pcm,
            wanted_at: self.turn,
        });
    }

    pub fn models_for(&self, key: &RenderKey) -> Result<Vec<Arc<Pcm>>, RenderKey> {
        key.model_keys()
            .into_iter()
            .map(|key| {
                let model = self.models.iter().find(|model| model.key == key);
                model.map(|model| model.pcm.clone()).ok_or(key)
            })
            .collect()
    }

    pub fn cached_models<'a>(
        &self,
        keys: impl Iterator<Item = &'a RenderKey>,
    ) -> Vec<(RenderKey, Arc<Pcm>)> {
        let needed: Vec<RenderKey> = keys.flat_map(RenderKey::model_keys).collect();
        self.models
            .iter()
            .filter(|model| needed.contains(&model.key))
            .map(|model| (model.key.clone(), model.pcm.clone()))
            .collect()
    }

    pub fn denoising(&self, key: &RenderKey) -> Option<u32> {
        let running = self.running.as_ref()?;
        match &running.job {
            Job::Denoise(model) if key.model_keys().contains(model) => {
                Some(running.control.percent())
            }
            _ => None,
        }
    }
}

impl App {
    pub(super) fn move_sources(&mut self, moves: &[(PathBuf, PathBuf)]) {
        for (old, new) in moves {
            if let Some(source) = self.sources.remove(old) {
                self.sources.insert(new.clone(), source);
            }
            for key in self.renders.keys_mut().filter(|key| key.source == *old) {
                key.source = new.clone();
            }
            let (from, to) = (Sound::Source(old.clone()), Sound::Source(new.clone()));
            if let Some(audio) = self.device_audio.remove(&from) {
                self.device_audio.insert(to.clone(), audio);
            }
            for (_, sound) in &mut self.playing {
                if sound.as_ref() == Some(&from) {
                    *sound = Some(to.clone());
                }
            }
            let reference = self.project.reference(new);
            for (tracks, _) in self.history.iter_mut().chain(&mut self.future) {
                for track in tracks.iter_mut().filter(|t| t.source == *old) {
                    track.source = reference.clone();
                }
            }
        }
    }

    pub(super) fn forget_source(&mut self, path: &Path) {
        let is_of_path = |item: &Render| item.key.source == path;
        for item in self.renders.items.iter().filter(|item| is_of_path(item)) {
            self.renders.shown.retain(|_, id| *id != item.id);
            self.device_audio.remove(&Sound::Render(item.id));
        }
        self.renders.items.retain(|item| !is_of_path(item));
        self.renders.forget_models(path);
        self.renders.cancel_dropped();
        let source = Sound::Source(path.to_path_buf());
        self.device_audio.remove(&source);
        for (_, sound) in &mut self.playing {
            if sound.as_ref() == Some(&source) {
                *sound = None;
            }
        }
    }

    pub(super) fn clear_renders(&mut self) {
        self.renders.clear();
        self.originals.clear();
        self.playing.clear();
    }
}
