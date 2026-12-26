use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use gpui::Context;

use super::render_cache::{Job, Render, Running, Sound, State};
use super::render_job::{Finished, Outcome, denoise, work};
use super::{App, DeviceAudio, Source};
use crate::audio::Pcm;
use crate::flow::Filter;
use crate::flow::key::RenderKey;
use crate::flow::render::{Control, Failure};
use crate::project::Track;

const SETTLE: Duration = Duration::from_millis(40);
const SHORT_SECONDS: u64 = 60;

struct Next {
    job: Job,
    key: RenderKey,
    source: Arc<Pcm>,
    models: Vec<Arc<Pcm>>,
}

impl Next {
    fn runs_model(&self) -> bool {
        matches!(self.job, Job::Denoise(_))
    }
}

impl App {
    pub fn filters_of<'a>(&'a self, track: &'a Track) -> &'a [Filter] {
        match &track.flow.changes {
            Some(changes) => &changes.filters,
            None => self.linked_filters(&track.flow),
        }
    }

    pub(super) fn toggle_original(&mut self, id: u64) {
        if !self.originals.remove(&id) {
            self.originals.insert(id);
        }
    }

    fn drop_unused_switches(&mut self) {
        let mut originals = std::mem::take(&mut self.originals);
        originals.retain(|id| {
            let track = self.project.track(*id);
            track.is_some_and(|t| !self.filters_of(t).is_empty())
        });
        self.originals = originals;
    }

    pub(super) fn tend_renders(&mut self, cx: &mut Context<Self>) {
        self.drop_unused_switches();
        let tracks = self.project.tracks.iter();
        let sources: Vec<PathBuf> = tracks.map(|t| self.project.resolve(&t.source)).collect();
        let keys: Vec<(u64, RenderKey)> = self
            .project
            .tracks
            .iter()
            .filter_map(|t| Some((t.id, RenderKey::of(&self.project, t, self.filters_of(t))?)))
            .collect();
        let renders = &mut self.renders;
        let wanted: HashMap<u64, u64> = keys
            .into_iter()
            .map(|(track, key)| (track, renders.claim(key)))
            .collect();
        if wanted != renders.wanted {
            renders.edited = wanted
                .iter()
                .filter(|(track, id)| renders.wanted.get(track) != Some(id))
                .map(|(track, _)| *track)
                .collect();
            renders.wanted = wanted;
            if renders.settled || renders.timer.is_none() {
                renders.settled = false;
                renders.timer = Some(cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(SETTLE).await;
                    this.update(cx, |app, cx| {
                        app.renders.settled = true;
                        cx.notify();
                    })
                    .ok();
                }));
            }
        }
        renders.show_and_drop(&sources);
        if renders.settled && renders.running.is_none() {
            self.start_next(cx);
        }
        self.refresh_playback();
    }

    fn rank(&self, track: &Track) -> u8 {
        if self.renders.edited.contains(&track.id) || self.plays(track.id) {
            0
        } else if self.selected == Some(track.id) {
            1
        } else {
            2
        }
    }

    fn next_for(&self, item: &Render) -> Option<Next> {
        let Some(Source::Ready(source)) = self.sources.get(&item.key.source) else {
            return None;
        };
        if !matches!(item.state, State::Queued) {
            return None;
        }
        let (job, key, models) = match self.renders.models_for(&item.key) {
            Ok(models) => (Job::Render(item.id), item.key.clone(), models),
            Err(missing) => {
                let models = self.renders.models_for(&missing).ok()?;
                (Job::Denoise(missing.clone()), missing, models)
            }
        };
        Some(Next {
            job,
            key,
            source: source.pcm.clone(),
            models,
        })
    }

    fn tracks_of(&self, job: &Job) -> Vec<u64> {
        let wanted = self.renders.wanted.iter();
        wanted
            .filter(|(_, id)| matches!(job, Job::Render(job) if job == *id))
            .map(|(track, _)| *track)
            .collect()
    }

    fn start_next(&mut self, cx: &mut Context<Self>) {
        let next = self
            .project
            .tracks
            .iter()
            .filter_map(|track| {
                let item = self.renders.item(*self.renders.wanted.get(&track.id)?)?;
                Some((self.rank(track), self.next_for(item)?))
            })
            .min_by_key(|(rank, next)| (next.runs_model(), *rank));
        let Some((_, next)) = next else {
            return;
        };
        let Next {
            job,
            key,
            source,
            models,
        } = next;
        let control = Arc::new(Control::default());
        self.renders.running = Some(Running {
            job: job.clone(),
            control: control.clone(),
            tracks: self.tracks_of(&job),
            is_short: source.frames() <= SHORT_SECONDS * source.rate as u64,
        });
        if let Job::Render(id) = job
            && let Some(item) = self.renders.item_mut(id)
        {
            item.state = State::Running;
        }
        let device_rate = self.engine.as_ref().map(|e| e.rate);
        let run = move || match job {
            Job::Denoise(_) => denoise(&source, &key, &models, &control).map(Outcome::Denoised),
            Job::Render(_) => {
                work(&source, &key, &models, device_rate, &control).map(Outcome::Rendered)
            }
        };
        cx.spawn(async move |this, cx| {
            let result = cx.background_executor().spawn(async move { run() }).await;
            this.update(cx, |app, cx| {
                app.publish(result);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn publish(&mut self, result: Result<Outcome, Failure>) {
        let Some(running) = self.renders.running.take() else {
            return;
        };
        let waiting = self.renders.waiting(&running);
        let result = if running.control.is_cancelled() {
            Err(Failure::Cancelled)
        } else {
            result
        };
        match (result, running.job) {
            (Ok(Outcome::Denoised(pcm)), Job::Denoise(key)) => self.renders.keep_model(key, pcm),
            (Ok(Outcome::Rendered(finished)), Job::Render(id)) => {
                self.store(id, finished);
                let shown = waiting.into_iter().map(|track| (track, id));
                self.renders.shown.extend(shown);
            }
            (Err(Failure::Cancelled), Job::Render(id)) => {
                if let Some(item) = self.renders.item_mut(id) {
                    item.state = State::Queued;
                }
            }
            (Err(Failure::Failed(reason)), job) => self.fail(&job, &reason),
            _ => {}
        }
    }

    fn store(&mut self, id: u64, finished: Finished) {
        let Some(item) = self.renders.item_mut(id) else {
            return;
        };
        item.state = State::Ready(finished.loaded);
        if let Some((rate, audio)) = finished.device
            && self.engine.as_ref().is_some_and(|e| e.rate == rate)
        {
            self.device_audio
                .insert(Sound::Render(id), DeviceAudio::Ready(audio));
        }
    }

    fn fail(&mut self, job: &Job, reason: &str) {
        let mut failed = Vec::new();
        for item in &mut self.renders.items {
            let is_hit = match job {
                Job::Render(id) => item.id == *id,
                Job::Denoise(key) => {
                    matches!(item.state, State::Queued) && item.key.model_keys().contains(key)
                }
            };
            if is_hit {
                item.state = State::Failed(reason.to_owned());
                failed.push(item.id);
            }
        }
        let wanted = &self.renders.wanted;
        let is_failed = |t: &&Track| wanted.get(&t.id).is_some_and(|id| failed.contains(id));
        if let Some(track) = self.project.tracks.iter().find(is_failed) {
            self.status = format!("{} plays its original sound: {reason}", track.name);
        }
    }
}
