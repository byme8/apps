mod action;
mod closing;
mod exporting;
mod files;
mod flow_edit;
mod flow_files;
mod flow_save;
mod history;
mod playing;
mod poll;
mod record;
mod render_cache;
mod render_job;
mod render_sources;
mod render_view;
mod rendering;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::{SystemTime, UNIX_EPOCH};

use gpui::{Context, Window};

pub use action::{Action, Dialog, Next, Target};
pub use flow_edit::Undo;

use crate::audio::Pcm;
use crate::devices::{self, Mic, Settings};
use crate::playback::Engine;
use crate::project::{Project, Track};
use crate::recorder::Recording;
use crate::ui_filters::Tab;
use crate::ui_record::{Phase, phase};
use crate::view::Ui;
use closing::{Closing, FINISHING};
use flow_files::FlowFiles;
use render_cache::{Renders, Sound};
pub use render_view::Processing;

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
    pub view: View,
    pub snap: bool,
    pub snap_guide: Option<f64>,
    pub recording: Option<Recording>,
    engine: Option<Engine>,
    opened: u64,
    playing_track: Option<u64>,
    playing: Vec<(u64, Option<Sound>)>,
    device_audio: HashMap<Sound, DeviceAudio>,
    pub(crate) renders: Renders,
    flow_files: FlowFiles,
    pub originals: HashSet<u64>,
    pub tab: Tab,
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
    closing: Closing,
    pub phase: Phase,
    phase_since: f64,
    phase_recording: bool,
    pub fresh_takes: Vec<u64>,
    pub reveal_take: bool,
    pub ui: Ui,
}

fn stamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl App {
    pub fn new(open: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let staging = devices::app_dir()
            .map(|d| d.join("unsaved"))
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
            view: View {
                start: 0.0,
                per_px: 0.01,
                fit: true,
            },
            snap: true,
            snap_guide: None,
            recording: None,
            engine: None,
            opened: 0,
            playing_track: None,
            playing: Vec::new(),
            device_audio: HashMap::new(),
            renders: Renders::default(),
            flow_files: FlowFiles::default(),
            originals: HashSet::new(),
            tab: Tab::default(),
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
            closing: Closing::default(),
            phase: phase(false, f64::INFINITY),
            phase_since: f64::NEG_INFINITY,
            phase_recording: false,
            fresh_takes: Vec::new(),
            reveal_take: false,
            ui: Ui::new(window, cx),
        };
        let _ = app.engine();
        if let Some(dir) = open {
            app.open_dir(&dir);
        }
        cx.observe_self(|app, cx| app.tend_renders(cx)).detach();
        app.start(window, cx);
        app
    }

    pub fn track(&self) -> Option<&Track> {
        self.project.track(self.selected?)
    }

    pub fn source(&self, track: &Track) -> Option<&Source> {
        self.sources.get(&self.project.resolve(&track.source))
    }

    pub fn should_close(&mut self) -> bool {
        if let Some(rec) = &self.recording {
            rec.stop();
            self.closing.after_recording = true;
            false
        } else if !self.exports.is_empty() {
            self.closing.after_export = true;
            self.status = FINISHING.into();
            false
        } else if self.dirty {
            self.dialog = Some(Dialog::Discard(Next::Quit));
            false
        } else {
            true
        }
    }
}
