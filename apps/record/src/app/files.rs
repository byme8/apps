use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::channel;

use gpui::{Context, Window};

use super::poll::decode;
use super::{App, Loaded, Next, Source, Target};
use crate::encode::Format;
use crate::mix;
use crate::project::{Project, Track};

impl App {
    fn prompt<T: 'static>(
        &self,
        dialog: impl Future<Output = T> + 'static,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, T) + 'static,
    ) {
        cx.spawn(async move |this, cx| {
            let picked = dialog.await;
            this.update(cx, |app, cx| {
                then(app, picked);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn import(&mut self, cx: &mut Context<Self>) {
        let dialog = rfd::AsyncFileDialog::new()
            .add_filter(
                "Audio",
                &["mp3", "ogg", "flac", "wav", "m4a", "aac", "opus"],
            )
            .pick_files();
        self.prompt(dialog, cx, |app, files| {
            let Some(files) = files else { return };
            for path in files.into_iter().map(|f| f.path().to_path_buf()) {
                let (tx, rx) = channel();
                std::thread::spawn(move || {
                    let result = decode(&path);
                    let _ = tx.send((path, result));
                });
                app.imports.push(rx);
            }
            app.status = "Importing...".into();
        });
    }

    pub(super) fn finish_import(&mut self, path: PathBuf, result: Result<Loaded, String>) {
        let loaded = match result {
            Ok(l) => l,
            Err(e) => {
                self.status = e;
                return;
            }
        };
        self.snapshot();
        let name = path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let mut track = Track::new(
            name.clone(),
            "Imported".into(),
            path.clone(),
            loaded.pcm.rate,
            loaded.pcm.frames(),
        );
        track.offset = self.cursor;
        let id = self.project.add_track(track, None);
        self.sources.insert(path, Source::Ready(Arc::new(loaded)));
        self.selected = Some(id);
        self.status = format!("Imported {name}. The file is referenced, not copied.");
    }

    pub(super) fn export(&mut self, target: Target, format: Format, cx: &mut Context<Self>) {
        let tracks: Vec<(Track, PathBuf)> = match target {
            Target::Mix => self
                .project
                .audible()
                .into_iter()
                .cloned()
                .collect::<Vec<_>>(),
            Target::Track(id) => self.project.track(id).cloned().into_iter().collect(),
        }
        .into_iter()
        .map(|t| {
            let p = self.project.resolve(&t.source);
            (t, p)
        })
        .collect();
        if tracks.is_empty() {
            self.status = "Nothing to export.".into();
            return;
        }
        let name = match target {
            Target::Mix => self.project.name.clone(),
            Target::Track(_) => tracks[0].0.name.clone(),
        };
        let dialog = rfd::AsyncFileDialog::new()
            .set_file_name(format!("{name}.{}", format.extension()))
            .add_filter(format.label(), &[format.extension()])
            .save_file();
        self.prompt(dialog, cx, move |app, file| {
            let Some(path) = file.map(|f| f.path().to_path_buf()) else {
                return;
            };
            let mut sources = app.ready_sources();
            let (tx, rx) = channel();
            std::thread::spawn(move || {
                let result = (|| {
                    for (_, p) in &tracks {
                        if !sources.contains_key(p) {
                            sources.insert(p.clone(), Arc::new(decode(p)?));
                        }
                    }
                    let pcm = match target {
                        Target::Mix => mix::mix(&tracks, &sources, 0.0)?,
                        Target::Track(_) => {
                            mix::track_audio(&tracks[0].0, &sources[&tracks[0].1].pcm)
                        }
                    };
                    crate::encode::write(&path, pcm, format)?;
                    Ok(path)
                })();
                let _ = tx.send(result);
            });
            app.exports.push(rx);
            app.status = format!("Exporting {name}...");
        });
    }

    pub(super) fn save(&mut self, cx: &mut Context<Self>) {
        if self.project.dir.is_some() {
            self.write();
            return;
        }
        let dialog = rfd::AsyncFileDialog::new()
            .set_title("Choose a folder for the project")
            .pick_folder();
        self.prompt(dialog, cx, |app, dir| {
            let Some(dir) = dir.map(|d| d.path().to_path_buf()) else {
                return;
            };
            app.adopt_dir(dir);
            app.write();
        });
    }

    fn adopt_dir(&mut self, dir: PathBuf) {
        self.project.name = dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.project.dir = Some(dir);
        let before: Vec<PathBuf> = self
            .project
            .tracks
            .iter()
            .map(|t| t.source.clone())
            .collect();
        if let Err(e) = self.project.adopt_recordings(&self.staging) {
            self.status = e;
        }
        for (old, track) in before.iter().zip(&self.project.tracks) {
            if let Some(source) = self.sources.remove(old) {
                self.sources
                    .insert(self.project.resolve(&track.source), source);
            }
        }
    }

    pub(super) fn write(&mut self) {
        match self.project.save() {
            Ok(()) => {
                self.dirty = false;
                let dir = self.project.dir.as_deref().unwrap_or(Path::new(""));
                self.status = format!("Saved {}", dir.display());
            }
            Err(e) => self.status = e,
        }
    }

    pub(super) fn open_dir(&mut self, dir: &Path) {
        match Project::load(dir) {
            Ok(project) => {
                self.reset(project);
                self.status = format!("Opened {}", dir.display());
            }
            Err(e) => self.status = e,
        }
    }

    fn reset(&mut self, project: Project) {
        self.selected = project.tracks.first().map(|t| t.id);
        self.project = project;
        self.dirty = false;
        self.sources.clear();
        self.history.clear();
        self.future.clear();
        self.stop_playback();
        self.device_audio.clear();
        self.selection = None;
        self.cursor = 0.0;
        self.view.fit = true;
        self.fresh_takes.clear();
    }

    pub(super) fn go(&mut self, next: Next, window: &mut Window, cx: &mut Context<Self>) {
        match next {
            Next::New => self.reset(Project::new()),
            Next::Open => {
                let dialog = rfd::AsyncFileDialog::new()
                    .add_filter("Project", &["json"])
                    .pick_file();
                self.prompt(dialog, cx, |app, file| {
                    if let Some(file) = file
                        && let Some(dir) = file.path().parent()
                    {
                        app.open_dir(dir);
                    }
                });
            }
            Next::Quit => {
                self.dirty = false;
                window.remove_window();
            }
        }
    }
}
