use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::edit::{self, Span};
use crate::flow::Flow;

pub const FILE_NAME: &str = "project.json";
pub const RECORDINGS_DIR: &str = "recordings";
const VERSION: u32 = 3;

#[derive(Deserialize)]
struct Header {
    version: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Modification {
    Cut { start: u64, end: u64 },
    Trim { start: u64, end: u64 },
}

impl Modification {
    pub fn range(&self) -> Span {
        match *self {
            Modification::Cut { start, end } | Modification::Trim { start, end } => {
                Span { start, end }
            }
        }
    }

    pub fn set_range(&mut self, span: Span) {
        match self {
            Modification::Cut { start, end } | Modification::Trim { start, end } => {
                (*start, *end) = (span.start, span.end);
            }
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Track {
    pub id: u64,
    pub name: String,
    pub group: String,
    pub source: PathBuf,
    pub rate: u32,
    pub frames: u64,
    pub offset: f64,
    pub mods: Vec<Modification>,
    #[serde(default)]
    pub muted: bool,
    #[serde(default)]
    pub solo: bool,
    #[serde(default)]
    pub notes: String,
    #[serde(default, skip_serializing_if = "Flow::is_plain")]
    pub flow: Flow,
}

impl Track {
    pub fn new(name: String, group: String, source: PathBuf, rate: u32, frames: u64) -> Self {
        Self {
            id: 0,
            name,
            group,
            source,
            rate,
            frames,
            offset: 0.0,
            mods: Vec::new(),
            muted: false,
            solo: false,
            notes: String::new(),
            flow: Flow::default(),
        }
    }

    pub fn keep(&self) -> Vec<Span> {
        edit::keep(self.frames, &self.mods)
    }

    pub fn seconds(&self) -> f64 {
        edit::length(&self.keep()) as f64 / self.rate.max(1) as f64
    }

    pub fn end(&self) -> f64 {
        self.offset + self.seconds()
    }

    pub fn local(&self, t: f64) -> u64 {
        let len = edit::length(&self.keep());
        (((t - self.offset) * self.rate as f64).max(0.0) as u64).min(len)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Project {
    pub version: u32,
    pub name: String,
    pub groups: Vec<String>,
    pub tracks: Vec<Track>,
    pub next_id: u64,
    #[serde(skip)]
    pub dir: Option<PathBuf>,
}

impl Project {
    pub fn new() -> Self {
        Self {
            version: VERSION,
            name: "Untitled".into(),
            groups: vec!["Recordings".into()],
            tracks: Vec::new(),
            next_id: 1,
            dir: None,
        }
    }

    pub fn load(dir: &Path) -> Result<Self, String> {
        let file = dir.join(FILE_NAME);
        let text =
            std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let invalid = |e: serde_json::Error| format!("{}: {e}", file.display());
        let Header { version } = serde_json::from_str(&text).map_err(invalid)?;
        if version > VERSION {
            return Err(format!(
                "{}: this project was made by a newer Record (version {version}; this one reads up to {VERSION}).",
                file.display()
            ));
        }
        let mut project: Project = serde_json::from_str(&text).map_err(invalid)?;
        project.version = VERSION;
        project.dir = Some(dir.to_path_buf());
        Ok(project)
    }

    pub fn save(&self) -> Result<(), String> {
        let dir = self.dir.as_ref().ok_or("The project has no folder yet")?;
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let file = dir.join(FILE_NAME);
        let temp = dir.join(format!("{FILE_NAME}.tmp"));
        std::fs::write(&temp, text).map_err(|e| format!("{}: {e}", temp.display()))?;
        std::fs::rename(&temp, &file).map_err(|e| format!("{}: {e}", file.display()))
    }

    pub fn resolve(&self, source: &Path) -> PathBuf {
        match &self.dir {
            Some(dir) if source.is_relative() => dir.join(source),
            _ => source.to_path_buf(),
        }
    }

    pub fn reference(&self, path: &Path) -> PathBuf {
        let within = |dir: &Path| path.strip_prefix(dir).map(Path::to_path_buf).ok();
        let dir = self.dir.as_deref();
        dir.and_then(within)
            .or_else(|| within(&std::path::absolute(dir?).ok()?))
            .unwrap_or_else(|| path.to_path_buf())
    }

    pub fn add_track(&mut self, mut track: Track, after: Option<u64>) -> u64 {
        if !self.groups.contains(&track.group) {
            self.groups.push(track.group.clone());
        }
        track.id = self.next_id;
        self.next_id += 1;
        track.source = self.reference(&track.source);
        let at = after
            .and_then(|id| self.tracks.iter().position(|t| t.id == id))
            .map_or(self.tracks.len(), |i| i + 1);
        self.tracks.insert(at, track);
        self.next_id - 1
    }

    pub fn track(&self, id: u64) -> Option<&Track> {
        self.tracks.iter().find(|t| t.id == id)
    }

    pub fn track_mut(&mut self, id: u64) -> Option<&mut Track> {
        self.tracks.iter_mut().find(|t| t.id == id)
    }

    pub fn end(&self) -> f64 {
        self.tracks.iter().map(Track::end).fold(0.0, f64::max)
    }

    pub fn group_names(&self) -> Vec<String> {
        let mut names = self.groups.clone();
        for track in &self.tracks {
            if !names.contains(&track.group) {
                names.push(track.group.clone());
            }
        }
        names
    }

    pub fn ordered(&self) -> Vec<&Track> {
        let names = self.group_names();
        let mut tracks = Vec::with_capacity(self.tracks.len());
        for name in &names {
            tracks.extend(self.tracks.iter().filter(|t| &t.group == name));
        }
        tracks
    }

    pub fn audible(&self) -> Vec<&Track> {
        let solo = self.tracks.iter().any(|t| t.solo);
        self.tracks
            .iter()
            .filter(|t| if solo { t.solo } else { !t.muted })
            .collect()
    }

    pub fn adopt_recordings(&mut self, staging: &Path) -> Result<(), String> {
        let dir = self.dir.clone().ok_or("The project has no folder yet")?;
        let target = dir.join(RECORDINGS_DIR);
        for track in &mut self.tracks {
            if track.source.is_relative() || !track.source.starts_with(staging) {
                continue;
            }
            std::fs::create_dir_all(&target).map_err(|e| format!("{}: {e}", target.display()))?;
            let name = track.source.file_name().unwrap_or_default().to_owned();
            let dest = target.join(&name);
            if !dest.exists() {
                move_file(&track.source, &dest)?;
            }
            track.source = PathBuf::from(RECORDINGS_DIR).join(name);
        }
        Ok(())
    }
}

fn move_file(from: &Path, to: &Path) -> Result<(), String> {
    if std::fs::rename(from, to).is_ok() {
        return Ok(());
    }
    std::fs::copy(from, to).map_err(|e| format!("{} -> {}: {e}", from.display(), to.display()))?;
    std::fs::remove_file(from).map_err(|e| format!("{}: {e}", from.display()))
}
