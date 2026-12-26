use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::channel;

use gpui::Context;

use super::poll::{decode, drain};
use super::render_cache::State;
use super::render_job::{denoise, work};
use super::{App, Dialog, Loaded, Target};
use crate::audio::Pcm;
use crate::encode::{self, Format};
use crate::flow::key::RenderKey;
use crate::flow::render::{Control, Failure};
use crate::mix;
use crate::project::Track;

enum Need {
    Source(PathBuf),
    Ready(Arc<Loaded>),
    Render(RenderKey),
}

pub(crate) struct Plan {
    target: Target,
    name: String,
    tracks: Vec<(Track, Need)>,
    sources: HashMap<PathBuf, Arc<Loaded>>,
    models: Vec<(RenderKey, Arc<Pcm>)>,
}

fn refusal(track: &Track, reason: &str) -> String {
    format!("{} cannot be exported: {reason}", track.name)
}

fn reason(failure: Failure) -> String {
    match failure {
        Failure::Failed(reason) => reason,
        Failure::Cancelled => "the filters were cancelled".into(),
    }
}

struct Worker {
    sources: HashMap<PathBuf, Arc<Loaded>>,
    models: Vec<(RenderKey, Arc<Pcm>)>,
    renders: Vec<(RenderKey, Arc<Pcm>)>,
}

impl Worker {
    fn source(&mut self, path: &Path) -> Result<Arc<Pcm>, String> {
        if let Some(loaded) = self.sources.get(path) {
            return Ok(loaded.pcm.clone());
        }
        let loaded = Arc::new(decode(path)?);
        self.sources.insert(path.to_path_buf(), loaded.clone());
        Ok(loaded.pcm.clone())
    }

    fn models(&mut self, source: &Pcm, key: &RenderKey) -> Result<Vec<Arc<Pcm>>, String> {
        let mut models = Vec::new();
        for key in key.model_keys() {
            let done = self.models.iter().find(|(done, _)| *done == key);
            let pcm = match done {
                Some((_, pcm)) => pcm.clone(),
                None => {
                    let pcm =
                        denoise(source, &key, &models, &Control::default()).map_err(reason)?;
                    self.models.push((key, pcm.clone()));
                    pcm
                }
            };
            models.push(pcm);
        }
        Ok(models)
    }

    fn render(&mut self, key: RenderKey) -> Result<Arc<Pcm>, String> {
        if let Some((_, pcm)) = self.renders.iter().find(|(done, _)| *done == key) {
            return Ok(pcm.clone());
        }
        let source = self.source(&key.source)?;
        let models = self.models(&source, &key)?;
        let finished = work(&source, &key, &models, None, &Control::default()).map_err(reason)?;
        let pcm = finished.loaded.pcm.clone();
        self.renders.push((key, pcm.clone()));
        Ok(pcm)
    }
}

impl Plan {
    fn run(self) -> Result<Pcm, String> {
        let mut worker = Worker {
            sources: self.sources,
            models: self.models,
            renders: Vec::new(),
        };
        let mut tracks = Vec::with_capacity(self.tracks.len());
        for (track, need) in self.tracks {
            let pcm = match need {
                Need::Source(path) => worker.source(&path),
                Need::Ready(loaded) => Ok(loaded.pcm.clone()),
                Need::Render(key) => worker.render(key),
            }
            .map_err(|reason| refusal(&track, &reason))?;
            tracks.push((track, pcm));
        }
        match self.target {
            Target::Mix => mix::mix(&tracks, 0.0),
            Target::Track(_) => {
                let (track, pcm) = tracks.first().ok_or("Nothing to export.")?;
                Ok(mix::track_audio(track, pcm))
            }
        }
    }
}

impl App {
    fn exported(&self, target: Target) -> Vec<&Track> {
        match target {
            Target::Mix => self.project.audible(),
            Target::Track(id) => self.project.track(id).into_iter().collect(),
        }
    }

    fn need(&self, track: &Track) -> Result<Need, String> {
        if let Some(problem) = self.flow_problem(track) {
            return Err(refusal(track, &problem));
        }
        let Some(key) = RenderKey::of(&self.project, track, self.filters_of(track)) else {
            return Ok(Need::Source(self.project.resolve(&track.source)));
        };
        match self.renders.state_of(&key) {
            Some(State::Ready(loaded)) => Ok(Need::Ready(loaded.clone())),
            Some(State::Failed(reason)) => Err(refusal(track, reason)),
            _ => Ok(Need::Render(key)),
        }
    }

    pub(super) fn begin_export(&mut self, target: Target) {
        self.check_linked_files();
        let refused = self
            .exported(target)
            .into_iter()
            .find_map(|track| self.need(track).err());
        match refused {
            Some(refusal) => self.status = refusal,
            None => self.dialog = Some(Dialog::Export(target, Format::Mp3)),
        }
    }

    pub(crate) fn plan_export(&mut self, target: Target) -> Result<Plan, String> {
        self.check_linked_files();
        let tracks = self
            .exported(target)
            .into_iter()
            .map(|track| Ok((track.clone(), self.need(track)?)))
            .collect::<Result<Vec<_>, String>>()?;
        let first = tracks.first().ok_or("Nothing to export.")?;
        let name = match target {
            Target::Mix => self.project.name.clone(),
            Target::Track(_) => first.0.name.clone(),
        };
        let pending = tracks.iter().filter_map(|(_, need)| match need {
            Need::Render(key) => Some(key),
            _ => None,
        });
        let models = self.renders.cached_models(pending);
        Ok(Plan {
            target,
            name,
            tracks,
            sources: self.ready_sources(),
            models,
        })
    }

    pub(super) fn export(&mut self, target: Target, format: Format, cx: &mut Context<Self>) {
        let plan = match self.plan_export(target) {
            Ok(plan) => plan,
            Err(e) => {
                self.status = e;
                return;
            }
        };
        let dialog = rfd::AsyncFileDialog::new()
            .set_file_name(format!("{}.{}", plan.name, format.extension()))
            .add_filter(format.label(), &[format.extension()])
            .save_file();
        self.prompt(dialog, cx, move |app, file| {
            let Some(file) = file else { return };
            match app.plan_export(target) {
                Ok(plan) => app.start_export(plan, file.path().to_path_buf(), format),
                Err(e) => app.status = e,
            }
        });
    }

    pub(crate) fn start_export(&mut self, plan: Plan, path: PathBuf, format: Format) {
        self.status = format!("Exporting {}...", plan.name);
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let run = move || {
                encode::write(&path, plan.run()?, format)?;
                Ok(path)
            };
            let result = catch_unwind(AssertUnwindSafe(run))
                .unwrap_or_else(|_| Err("The export stopped unexpectedly.".into()));
            let _ = tx.send(result);
        });
        self.exports.push(rx);
    }

    pub(super) fn collect_exports(&mut self) {
        for result in drain(&mut self.exports) {
            self.status = match result {
                Ok(path) => format!("Exported {}", path.display()),
                Err(e) => {
                    self.closing.note_failure(&e);
                    e
                }
            };
        }
    }
}
