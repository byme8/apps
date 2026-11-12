use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use eframe::egui::{self, Frame, Key, KeyboardShortcut, Margin, Modifiers, Ui, ViewportCommand};
use ui_kit::chrome::{self, TITLE_HEIGHT};
use ui_kit::inspect;

use crate::audio::{self, Pcm};
use crate::devices::{self, Mic, Settings};
use crate::edit;
use crate::encode::Format;
use crate::mix;
use crate::playback::{Engine, Voice};
use crate::project::{Project, RECORDINGS_DIR, Track};
use crate::recorder::{Part, Recording};
use crate::theme;
use crate::ui_record::{Phase, phase};

pub struct Loaded {
    pub pcm: Arc<Pcm>,
    pub peaks: Vec<(f32, f32)>,
}

enum DeviceAudio {
    Pending(Receiver<Result<Arc<Pcm>, String>>),
    Ready(Arc<Pcm>),
    Failed(String),
}

pub enum Source {
    Loading(Receiver<Result<Loaded, String>>),
    Ready(Arc<Loaded>),
    Failed(String),
}

#[derive(Clone, Copy, PartialEq)]
pub enum Target {
    Mix,
    Track(u64),
}

pub enum Dialog {
    Rename(u64, String),
    NewGroup(String),
    Export(Target, Format),
    Discard(Next),
    Mics,
}

#[derive(Clone, Copy)]
pub enum Next {
    New,
    Open,
    Quit,
}

pub enum Action {
    New,
    Open,
    Save,
    Import,
    Export(Target),
    ExportAs(Target, Format),
    BeginRename(u64),
    BeginGroup,
    Mics,
    Select(u64),
    ToggleRecord,
    TogglePlay,
    PlayFrom(f64),
    PlayTrack(u64),
    Cut,
    Trim,
    Split,
    Undo,
    Redo,
    RemoveTrack(u64),
    MoveTrack(u64, String),
    RenameTrack(u64, String),
    AddGroup(String),
    Mute(u64),
    Solo(u64),
    RemoveMod(u64, usize),
    MoveMic(usize, isize),
    ToggleMic(usize),
    Reveal(u64),
    Go(Next),
}

pub enum Drag {
    Select(f64),
    Move { track: u64, grab: f64 },
}

pub struct View {
    pub start: f64,
    pub per_px: f64,
    pub fit: bool,
}

pub struct App {
    pub project: Project,
    pub dirty: bool,
    pub settings: Settings,
    pub mics: Vec<Mic>,
    pub sources: HashMap<PathBuf, Source>,
    pub selected: Option<u64>,
    pub cursor: f64,
    pub selection: Option<(f64, f64)>,
    pub drag: Option<Drag>,
    pub view: View,
    pub snap: bool,
    pub snap_guide: Option<f64>,
    pub recording: Option<Recording>,
    engine: Option<Engine>,
    playing_track: Option<u64>,
    device_audio: HashMap<PathBuf, DeviceAudio>,
    pub status: String,
    pub log: Vec<String>,
    pub dialog: Option<Dialog>,
    editing: bool,
    history: Vec<(Vec<Track>, Vec<String>)>,
    future: Vec<(Vec<Track>, Vec<String>)>,
    mics_at: f64,
    staging: PathBuf,
    imports: Vec<Receiver<(PathBuf, Result<Loaded, String>)>>,
    exports: Vec<Receiver<Result<PathBuf, String>>>,
    quit_after_recording: bool,
    pub phase: Phase,
    phase_since: f64,
    phase_recording: bool,
    pub fresh_takes: Vec<u64>,
    pub reveal_take: bool,
}

fn decode(path: &Path) -> Result<Loaded, String> {
    audio::decode_file(path).map(|pcm| Loaded { peaks: audio::peaks(&pcm), pcm: Arc::new(pcm) })
}

fn stamp() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn drain<T>(receivers: &mut Vec<Receiver<T>>) -> Vec<T> {
    let mut done = Vec::new();
    receivers.retain(|rx| match rx.try_recv() {
        Ok(v) => {
            done.push(v);
            false
        }
        Err(e) => e == TryRecvError::Empty,
    });
    done
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, open: Option<PathBuf>) -> Self {
        theme::install(&cc.egui_ctx);
        inspect::install(&cc.egui_ctx);
        let staging = devices::app_dirs()
            .map(|d| d.data_local_dir().join("unsaved"))
            .unwrap_or_else(std::env::temp_dir)
            .join(stamp().to_string());
        let mut app = Self {
            project: Project::new(),
            dirty: false,
            settings: Settings::load(),
            mics: Vec::new(),
            sources: HashMap::new(),
            selected: None,
            cursor: 0.0,
            selection: None,
            drag: None,
            view: View { start: 0.0, per_px: 0.01, fit: true },
            snap: true,
            snap_guide: None,
            recording: None,
            engine: None,
            playing_track: None,
            device_audio: HashMap::new(),
            status: String::new(),
            log: Vec::new(),
            dialog: None,
            editing: false,
            history: Vec::new(),
            future: Vec::new(),
            mics_at: f64::NEG_INFINITY,
            staging,
            imports: Vec::new(),
            exports: Vec::new(),
            quit_after_recording: false,
            phase: phase(false, f64::INFINITY),
            phase_since: f64::NEG_INFINITY,
            phase_recording: false,
            fresh_takes: Vec::new(),
            reveal_take: false,
        };
        let _ = app.engine();
        if let Some(dir) = open {
            app.open_dir(&dir);
        }
        app
    }

    pub fn track(&self) -> Option<&Track> {
        self.project.track(self.selected?)
    }

    pub fn source(&self, track: &Track) -> Option<&Source> {
        self.sources.get(&self.project.resolve(&track.source))
    }

    pub fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    pub fn begin_edit(&mut self) {
        if !self.editing {
            self.snapshot();
            self.editing = true;
        }
    }

    fn ready_sources(&self) -> HashMap<PathBuf, Arc<Loaded>> {
        self.sources
            .iter()
            .filter_map(|(p, s)| match s {
                Source::Ready(l) => Some((p.clone(), l.clone())),
                _ => None,
            })
            .collect()
    }

    fn poll(&mut self, ctx: &egui::Context, now: f64) {
        if now - self.mics_at > 2.0 && self.recording.is_none() {
            self.mics_at = now;
            self.mics = devices::inputs();
            if self.settings.learn(&self.mics) {
                let _ = self.settings.save();
            }
        }
        let wanted: Vec<PathBuf> = self.project.tracks.iter().map(|t| self.project.resolve(&t.source)).collect();
        for path in wanted {
            self.sources.entry(path.clone()).or_insert_with(|| {
                let (tx, rx) = channel();
                std::thread::spawn(move || {
                    let _ = tx.send(decode(&path));
                });
                Source::Loading(rx)
            });
        }
        for source in self.sources.values_mut() {
            if let Source::Loading(rx) = source
                && let Ok(result) = rx.try_recv()
            {
                *source = match result {
                    Ok(loaded) => Source::Ready(Arc::new(loaded)),
                    Err(e) => Source::Failed(e),
                };
            }
        }
        for (path, result) in drain(&mut self.imports) {
            self.finish_import(path, result);
        }
        for result in drain(&mut self.exports) {
            self.status = match result {
                Ok(path) => format!("Exported {}", path.display()),
                Err(e) => e,
            };
        }
        self.prepare_device_audio();
        if let Some(rec) = &mut self.recording {
            self.log.append(&mut rec.live.log.lock().unwrap());
            if let Some(parts) = rec.finished() {
                self.recording = None;
                self.finish_recording(parts);
                if self.quit_after_recording {
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
        }
        if self.editing && !ctx.input(|i| i.pointer.any_down()) && ctx.memory(|m| m.focused().is_none()) {
            self.editing = false;
        }
        let busy = self.recording.is_some()
            || self.play_position().is_some()
            || self.device_audio.values().any(|a| matches!(a, DeviceAudio::Pending(_)))
            || !self.imports.is_empty()
            || !self.exports.is_empty()
            || self.sources.values().any(|s| matches!(s, Source::Loading(_)));
        ctx.request_repaint_after(Duration::from_millis(if busy { 30 } else { 1000 }));
    }

    fn snapshot(&mut self) {
        self.history.push((self.project.tracks.clone(), self.project.groups.clone()));
        self.future.clear();
        self.dirty = true;
    }

    fn restore(&mut self, undo: bool) {
        let (from, to) = if undo {
            (&mut self.history, &mut self.future)
        } else {
            (&mut self.future, &mut self.history)
        };
        let Some((tracks, groups)) = from.pop() else { return };
        let tracks = std::mem::replace(&mut self.project.tracks, tracks);
        let groups = std::mem::replace(&mut self.project.groups, groups);
        to.push((tracks, groups));
        if self.track().is_none() {
            self.selected = self.project.tracks.first().map(|t| t.id);
        }
        self.selection = None;
        self.dirty = true;
        self.stop_playback();
    }

    fn select(&mut self, id: u64) {
        if self.selected != Some(id) {
            self.selected = Some(id);
            self.selection = None;
        }
    }

    fn change_track(&mut self, f: impl FnOnce(&mut Track, u64, u64) -> Result<(), String>) {
        let Some(track) = self.track() else {
            self.status = "Select a track first.".into();
            return;
        };
        let (a, b) = self.selection.unwrap_or((self.cursor, self.cursor));
        let (la, lb) = (track.local(a), track.local(b));
        let mut changed = track.clone();
        match f(&mut changed, la, lb) {
            Ok(()) => {
                self.snapshot();
                self.stop_playback();
                self.selection = None;
                if let Some(t) = self.project.track_mut(changed.id) {
                    *t = changed;
                }
            }
            Err(e) => self.status = e,
        }
    }

    fn split(&mut self) {
        let Some(track) = self.track().cloned() else { return };
        let keep = track.keep();
        let t = track.local(self.cursor);
        let at = edit::source_at(&keep, t).filter(|_| t > 0);
        let Some(at) = at else {
            self.status = "Place the cursor inside the selected track to split it.".into();
            return;
        };
        self.snapshot();
        let mut second = track.clone();
        second.name = format!("{} (2)", track.name);
        second.offset = track.offset + t as f64 / track.rate as f64;
        second.mods.push(crate::project::Modification::Trim { start: at, end: track.frames });
        if let Some(first) = self.project.track_mut(track.id) {
            first.mods.push(crate::project::Modification::Trim { start: 0, end: at });
        }
        second.source = self.project.resolve(&track.source);
        let id = self.project.add_track(second, Some(track.id));
        self.selected = Some(id);
        self.status = format!("Split {} into two tracks.", track.name);
    }

    pub fn play_position(&self) -> Option<f64> {
        self.engine.as_ref()?.position()
    }

    pub fn playing_track(&self) -> Option<u64> {
        self.play_position().and(self.playing_track)
    }

    pub fn stop_playback(&self) {
        if let Some(engine) = &self.engine {
            engine.stop();
        }
    }

    fn engine(&mut self) -> Option<&Engine> {
        if self.engine.as_ref().is_none_or(Engine::dead) {
            match Engine::open() {
                Ok(engine) => {
                    if self.engine.as_ref().is_none_or(|old| old.rate != engine.rate) {
                        self.device_audio.clear();
                    }
                    self.engine = Some(engine);
                }
                Err(e) => {
                    self.engine = None;
                    self.status = e;
                }
            }
        }
        self.engine.as_ref()
    }

    fn prepare_device_audio(&mut self) {
        let Some(rate) = self.engine.as_ref().map(|e| e.rate) else { return };
        for (path, source) in &self.sources {
            let Source::Ready(loaded) = source else { continue };
            if self.device_audio.contains_key(path) {
                continue;
            }
            let entry = if loaded.pcm.rate == rate {
                DeviceAudio::Ready(loaded.pcm.clone())
            } else {
                let (tx, rx) = channel();
                let pcm = loaded.pcm.clone();
                std::thread::spawn(move || {
                    let _ = tx.send(Pcm::clone(&pcm).resample(rate).map(Arc::new));
                });
                DeviceAudio::Pending(rx)
            };
            self.device_audio.insert(path.clone(), entry);
        }
        for audio in self.device_audio.values_mut() {
            if let DeviceAudio::Pending(rx) = audio
                && let Ok(result) = rx.try_recv()
            {
                *audio = match result {
                    Ok(pcm) => DeviceAudio::Ready(pcm),
                    Err(e) => DeviceAudio::Failed(e),
                };
            }
        }
    }

    fn play(&mut self, from: Option<f64>, only: Option<u64>) {
        let toggles_off = match only {
            Some(id) => from.is_none() && self.playing_track() == Some(id),
            None => self.play_position().is_some() && from.is_none(),
        };
        if toggles_off {
            self.stop_playback();
            return;
        }
        self.playing_track = only;
        let tracks: Vec<Track> = match only {
            Some(id) => self.project.track(id).cloned().into_iter().collect(),
            None => self.project.audible().into_iter().cloned().collect(),
        };
        let end = tracks.iter().map(Track::end).fold(0.0, f64::max);
        let (a, b) = match (from, self.selection, only) {
            (Some(t), _, _) => (t, end),
            (None, Some(range), None) => range,
            (None, _, Some(_)) => {
                let t = &tracks[0];
                if (t.offset..t.end()).contains(&self.cursor) { (self.cursor, end) } else { (t.offset, end) }
            }
            (None, None, None) if self.cursor < end => (self.cursor, end),
            _ => (0.0, end),
        };
        let Some(rate) = self.engine().map(|e| e.rate) else { return };
        let mut voices = Vec::new();
        let mut waiting = Vec::new();
        for track in &tracks {
            match self.device_audio.get(&self.project.resolve(&track.source)) {
                Some(DeviceAudio::Ready(audio)) => {
                    let ratio = rate as f64 / track.rate.max(1) as f64;
                    let scale = |f: u64| (f as f64 * ratio).round() as u64;
                    voices.push(Voice {
                        audio: audio.clone(),
                        spans: track.keep().iter().map(|s| (scale(s.start), scale(s.end))).collect(),
                        offset: (track.offset * rate as f64).round() as i64,
                    });
                }
                Some(DeviceAudio::Failed(e)) => self.status = e.clone(),
                _ => waiting.push(track.name.clone()),
            }
        }
        if !waiting.is_empty() {
            self.status = format!("Still preparing {} for playback.", waiting.join(", "));
        }
        if let Some(engine) = &self.engine {
            engine.play(voices, a, b);
        }
    }

    fn toggle_record(&mut self) {
        if let Some(rec) = &self.recording {
            rec.stop();
            return;
        }
        self.stop_playback();
        let ranked = self.settings.ranked_ids();
        if ranked.is_empty() {
            self.status = "No microphone is enabled. Open the microphone settings to enable one.".into();
            return;
        }
        let dir = match &self.project.dir {
            Some(dir) => dir.join(RECORDINGS_DIR),
            None => self.staging.clone(),
        };
        match Recording::start(ranked, dir, format!("take-{}", stamp())) {
            Ok(r) => {
                self.log.clear();
                self.fresh_takes.clear();
                self.recording = Some(r);
            }
            Err(e) => self.status = e,
        }
    }

    fn finish_recording(&mut self, parts: Vec<Part>) {
        if parts.is_empty() {
            self.status = "Nothing was recorded.".into();
            return;
        }
        self.snapshot();
        let n = self.project.tracks.iter().filter(|t| t.name.starts_with("Take ")).count() + 1;
        let mut offset = self.cursor;
        let mut takes = Vec::new();
        for (i, part) in parts.iter().enumerate() {
            let name = if parts.len() == 1 { format!("Take {n}") } else { format!("Take {n}.{}", i + 1) };
            let mut track = Track::new(name, "Recordings".into(), part.path.clone(), part.rate, part.frames);
            track.notes = format!("Recorded with {}", part.device);
            track.offset = offset;
            offset += part.frames as f64 / part.rate as f64;
            takes.push(self.project.add_track(track, None));
        }
        self.selected = takes.last().copied();
        self.fresh_takes = takes;
        self.reveal_take = true;
        if self.project.dir.is_some() {
            self.save();
        } else {
            self.status = "Recorded. Save the project to give the recording a permanent folder.".into();
        }
    }

    fn import(&mut self) {
        let Some(files) = rfd::FileDialog::new()
            .add_filter("Audio", &["mp3", "ogg", "flac", "wav", "m4a", "aac", "opus"])
            .pick_files()
        else {
            return;
        };
        for path in files {
            let (tx, rx) = channel();
            std::thread::spawn(move || {
                let result = decode(&path);
                let _ = tx.send((path, result));
            });
            self.imports.push(rx);
        }
        self.status = "Importing...".into();
    }

    fn finish_import(&mut self, path: PathBuf, result: Result<Loaded, String>) {
        let loaded = match result {
            Ok(l) => l,
            Err(e) => {
                self.status = e;
                return;
            }
        };
        self.snapshot();
        let name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let mut track = Track::new(name.clone(), "Imported".into(), path.clone(), loaded.pcm.rate, loaded.pcm.frames());
        track.offset = self.cursor;
        let id = self.project.add_track(track, None);
        self.sources.insert(path, Source::Ready(Arc::new(loaded)));
        self.selected = Some(id);
        self.status = format!("Imported {name}. The file is referenced, not copied.");
    }

    fn export(&mut self, target: Target, format: Format) {
        let tracks: Vec<(Track, PathBuf)> = match target {
            Target::Mix => self.project.audible().into_iter().cloned().collect::<Vec<_>>(),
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
        let Some(path) = rfd::FileDialog::new()
            .set_file_name(format!("{name}.{}", format.extension()))
            .add_filter(format.label(), &[format.extension()])
            .save_file()
        else {
            return;
        };
        let mut sources = self.ready_sources();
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
                    Target::Track(_) => mix::track_audio(&tracks[0].0, &sources[&tracks[0].1].pcm),
                };
                crate::encode::write(&path, pcm, format)?;
                Ok(path)
            })();
            let _ = tx.send(result);
        });
        self.exports.push(rx);
        self.status = format!("Exporting {name}...");
    }

    pub fn save(&mut self) {
        if self.project.dir.is_none() {
            let Some(dir) = rfd::FileDialog::new().set_title("Choose a folder for the project").pick_folder() else {
                return;
            };
            self.project.name = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            self.project.dir = Some(dir);
            let before: Vec<PathBuf> = self.project.tracks.iter().map(|t| t.source.clone()).collect();
            if let Err(e) = self.project.adopt_recordings(&self.staging) {
                self.status = e;
            }
            for (old, track) in before.iter().zip(&self.project.tracks) {
                if let Some(source) = self.sources.remove(old) {
                    self.sources.insert(self.project.resolve(&track.source), source);
                }
            }
        }
        match self.project.save() {
            Ok(()) => {
                self.dirty = false;
                let dir = self.project.dir.as_deref().unwrap_or(Path::new(""));
                self.status = format!("Saved {}", dir.display());
            }
            Err(e) => self.status = e,
        }
    }

    fn open_dir(&mut self, dir: &Path) {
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

    fn go(&mut self, next: Next, ctx: &egui::Context) {
        match next {
            Next::New => self.reset(Project::new()),
            Next::Open => {
                if let Some(file) = rfd::FileDialog::new().add_filter("Project", &["json"]).pick_file()
                    && let Some(dir) = file.parent()
                {
                    self.open_dir(&dir.to_path_buf());
                }
            }
            Next::Quit => {
                self.dirty = false;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }

    fn with_track(&mut self, id: u64, f: impl FnOnce(&mut Track)) {
        self.snapshot();
        if let Some(t) = self.project.track_mut(id) {
            f(t);
        }
    }

    fn apply(&mut self, action: Action, ctx: &egui::Context) {
        match action {
            Action::New | Action::Open if self.dirty => {
                let next = if matches!(action, Action::New) { Next::New } else { Next::Open };
                self.dialog = Some(Dialog::Discard(next));
            }
            Action::New => self.go(Next::New, ctx),
            Action::Open => self.go(Next::Open, ctx),
            Action::Go(next) => self.go(next, ctx),
            Action::Save => self.save(),
            Action::Import => self.import(),
            Action::Export(target) => self.dialog = Some(Dialog::Export(target, Format::Mp3)),
            Action::ExportAs(target, format) => self.export(target, format),
            Action::BeginRename(id) => {
                let name = self.project.track(id).map(|t| t.name.clone()).unwrap_or_default();
                self.dialog = Some(Dialog::Rename(id, name));
            }
            Action::BeginGroup => self.dialog = Some(Dialog::NewGroup(String::new())),
            Action::Mics => self.dialog = Some(Dialog::Mics),
            Action::Select(id) => self.select(id),
            Action::ToggleRecord => self.toggle_record(),
            Action::TogglePlay => self.play(None, None),
            Action::PlayFrom(t) => self.play(Some(t), self.playing_track()),
            Action::PlayTrack(id) => self.play(None, Some(id)),
            Action::Cut => self.change_track(|track, a, b| {
                if a >= b {
                    return Err("Select a range on the track to cut.".into());
                }
                let cuts = edit::cuts(&track.keep(), a, b);
                track.mods.extend(cuts);
                Ok(())
            }),
            Action::Trim => self.change_track(|track, a, b| {
                if a >= b {
                    return Err("Select the range of the track to keep.".into());
                }
                let trim = edit::trim(&track.keep(), a, b).ok_or("The selection is outside the track.")?;
                track.mods.push(trim);
                track.offset += a as f64 / track.rate as f64;
                Ok(())
            }),
            Action::Split => self.split(),
            Action::Undo => self.restore(true),
            Action::Redo => self.restore(false),
            Action::RemoveTrack(id) => {
                self.snapshot();
                self.project.tracks.retain(|t| t.id != id);
                if self.selected == Some(id) {
                    self.selected = None;
                }
            }
            Action::MoveTrack(id, group) => self.with_track(id, |t| t.group = group),
            Action::RenameTrack(_, name) if name.is_empty() => {}
            Action::RenameTrack(id, name) => self.with_track(id, |t| t.name = name),
            Action::AddGroup(name) => {
                if !name.is_empty() && !self.project.groups.contains(&name) {
                    self.snapshot();
                    self.project.groups.push(name);
                }
            }
            Action::Mute(id) => self.with_track(id, |t| t.muted = !t.muted),
            Action::Solo(id) => self.with_track(id, |t| t.solo = !t.solo),
            Action::RemoveMod(id, index) => self.with_track(id, |t| {
                if index < t.mods.len() {
                    t.mods.remove(index);
                }
            }),
            Action::MoveMic(i, by) => {
                let j = i as isize + by;
                if j >= 0 && (j as usize) < self.settings.priority.len() {
                    self.settings.priority.swap(i, j as usize);
                    let _ = self.settings.save();
                }
            }
            Action::ToggleMic(i) => {
                if let Some(m) = self.settings.priority.get_mut(i) {
                    m.enabled = !m.enabled;
                    let _ = self.settings.save();
                }
            }
            Action::Reveal(id) => {
                if let Some(t) = self.project.track(id) {
                    let path = self.project.resolve(&t.source);
                    let _ = std::process::Command::new("explorer").arg("/select,").arg(path).spawn();
                }
            }
        }
    }

    fn keys(&self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        if self.dialog.is_some() || ctx.egui_wants_keyboard_input() {
            return;
        }
        let ctrl = |key| KeyboardShortcut::new(Modifiers::COMMAND, key);
        ctx.input_mut(|i| {
            let shortcuts = [
                (ctrl(Key::S), Action::Save),
                (ctrl(Key::O), Action::Open),
                (ctrl(Key::N), Action::New),
                (ctrl(Key::I), Action::Import),
                (ctrl(Key::E), Action::Export(Target::Mix)),
                (ctrl(Key::T), Action::Trim),
                (KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z), Action::Redo),
                (ctrl(Key::Z), Action::Undo),
                (ctrl(Key::Y), Action::Redo),
            ];
            for (shortcut, action) in shortcuts {
                if i.consume_shortcut(&shortcut) {
                    actions.push(action);
                }
            }
            for (key, action) in [
                (Key::Space, Action::TogglePlay),
                (Key::R, Action::ToggleRecord),
                (Key::Delete, Action::Cut),
                (Key::S, Action::Split),
            ] {
                if i.consume_key(Modifiers::NONE, key) {
                    actions.push(action);
                }
            }
            if let Some(id) = self.selected
                && i.consume_key(Modifiers::NONE, Key::M)
            {
                actions.push(Action::Mute(id));
            }
            let ids: Vec<u64> = self.project.ordered().iter().map(|t| t.id).collect();
            let at = self.selected.and_then(|s| ids.iter().position(|&x| x == s));
            for (key, by) in [(Key::ArrowDown, 1isize), (Key::ArrowUp, -1)] {
                if i.key_pressed(key) && !ids.is_empty() {
                    let next = at.map_or(0, |a| (a as isize + by).clamp(0, ids.len() as isize - 1) as usize);
                    actions.push(Action::Select(ids[next]));
                }
            }
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        self.poll(&ctx, now);
        if ctx.input(|i| i.viewport().close_requested()) && (self.recording.is_some() || self.dirty) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            if let Some(rec) = &self.recording {
                rec.stop();
                self.quit_after_recording = true;
            } else {
                self.dialog = Some(Dialog::Discard(Next::Quit));
            }
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.selection = None;
        }

        let recording = self.recording.is_some();
        if recording != self.phase_recording {
            self.phase_recording = recording;
            self.phase_since = now;
        }
        self.phase = phase(recording, now - self.phase_since);
        if self.phase.moving {
            ctx.request_repaint();
        }
        let live = recording && self.phase.lanes <= 0.0;

        let mut actions = Vec::new();
        self.keys(&ctx, &mut actions);
        let chrome_frame = Frame::new().fill(theme::PANEL);
        egui::Panel::top("titlebar").frame(chrome_frame).exact_size(TITLE_HEIGHT).show(ui, |ui| {
            chrome::title_bar(ui, |ui| crate::ui_bar::title(self, ui, &mut actions));
        });
        egui::Panel::bottom("status").frame(chrome_frame.inner_margin(Margin::symmetric(14, 5))).show(ui, |ui| {
            crate::ui_bar::status(self, ui);
        });
        egui::Panel::right("modifications")
            .frame(chrome_frame.inner_margin(Margin::same(18)))
            .default_size(300.0)
            .min_size(260.0)
            .show(ui, |ui| {
                ui.take_available_width();
                if live {
                    ui.set_opacity(self.phase.live);
                    crate::ui_record::side(self, ui);
                } else {
                    ui.set_opacity(self.phase.lanes);
                    crate::ui_mods::panel(self, ui, &mut actions);
                }
            });
        let canvas = Frame::new().fill(theme::CANVAS);
        egui::CentralPanel::default().frame(canvas).show(ui, |ui| {
            let full = ui.available_rect_before_wrap();
            let (bar, stage) = full.split_top_bottom_at_y(full.top() + crate::ui_tools::HEIGHT);
            crate::ui_tools::row(self, ui, bar, &mut actions);
            ui.scope_builder(egui::UiBuilder::new().max_rect(stage), |ui| {
                if live {
                    crate::ui_record::live(self, ui);
                } else {
                    ui.set_opacity(self.phase.lanes);
                    crate::ui_wave::view(self, ui, &mut actions);
                }
            });
        });
        crate::ui_bar::dialogs(self, &ctx, &mut actions);
        for action in actions {
            self.apply(action, &ctx);
        }
        chrome::window_edges(&ctx);
    }
}
