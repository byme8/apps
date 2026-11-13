use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Map, Value, json};
use windows::Win32::System::SystemInformation::GetLocalTime;

use crate::column_widths::{self, Widths};
use crate::groups::{Field, GroupDef};
use crate::tree::{Column, Sort};

const FILE_NAME: &str = "settings.json";
const GROUPS: &str = "groups";
const SPEED: &str = "update_speed";
const SORT: &str = "sort";
const SORT_COLUMN: &str = "column";
const SORT_DESCENDING: &str = "descending";
const VIEW: &str = "view";
const CPU_GRAPH: &str = "cpu_graph";
const PERFORMANCE: &str = "performance";
const PROCESSES: &str = "processes";
const LOGICAL: &str = "logical";
const OVERALL: &str = "overall";

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum View {
    #[default]
    Processes,
    Performance,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Speed {
    High,
    #[default]
    Normal,
    Low,
    Paused,
}

impl Speed {
    pub const ALL: [Speed; 4] = [Speed::High, Speed::Normal, Speed::Low, Speed::Paused];

    pub fn interval(self) -> Option<Duration> {
        match self {
            Speed::High => Some(Duration::from_millis(500)),
            Speed::Normal => Some(Duration::from_secs(1)),
            Speed::Low => Some(Duration::from_secs(4)),
            Speed::Paused => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Speed::High => "High",
            Speed::Normal => "Normal",
            Speed::Low => "Low",
            Speed::Paused => "Paused",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Speed::High => "high",
            Speed::Normal => "normal",
            Speed::Low => "low",
            Speed::Paused => "paused",
        }
    }

    fn from_key(key: &str) -> Option<Speed> {
        Self::ALL.into_iter().find(|s| s.key() == key)
    }
}

pub struct Settings {
    pub speed: Speed,
    pub sort: Sort,
    pub groups: Vec<GroupDef>,
    pub view: View,
    pub logical: bool,
    pub widths: Widths,
    other: Map<String, Value>,
    path: Option<PathBuf>,
}

impl Settings {
    pub fn load() -> (Settings, Option<String>) {
        let dir = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(Path::to_path_buf));
        Self::load_in(dir.as_deref())
    }

    pub fn load_in(dir: Option<&Path>) -> (Settings, Option<String>) {
        let path = dir.map(|dir| dir.join(FILE_NAME));
        let mut settings = Settings {
            speed: Speed::default(),
            sort: Sort::default(),
            groups: Vec::new(),
            view: View::default(),
            logical: false,
            widths: Widths::default(),
            other: Map::new(),
            path,
        };
        let Some(path) = settings.path.clone() else {
            return (
                settings,
                Some("Settings could not be located, so defaults are in use.".into()),
            );
        };
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == ErrorKind::NotFound => return (settings, None),
            Err(e) => {
                return (
                    settings,
                    Some(format!(
                        "Settings could not be read, so defaults are in use: {e}."
                    )),
                );
            }
        };
        match serde_json::from_str::<Value>(&text) {
            Ok(Value::Object(map)) => {
                settings.read(&map);
                settings.other = map;
                (settings, None)
            }
            _ => {
                let notice = set_aside(&path);
                (settings, Some(notice))
            }
        }
    }

    fn read(&mut self, map: &Map<String, Value>) {
        if let Some(speed) = map
            .get(SPEED)
            .and_then(Value::as_str)
            .and_then(Speed::from_key)
        {
            self.speed = speed;
        }
        let sort = map.get(SORT);
        if let Some(column) = sort
            .and_then(|s| s.get(SORT_COLUMN))
            .and_then(Value::as_str)
            .and_then(Column::from_key)
        {
            let descending = sort
                .and_then(|s| s.get(SORT_DESCENDING))
                .and_then(Value::as_bool)
                .unwrap_or(column.default_descending());
            self.sort = Sort { column, descending };
        }
        if let Some(list) = map.get(GROUPS).and_then(Value::as_array) {
            self.groups = list.iter().filter_map(read_group).collect();
        }
        if map.get(VIEW).and_then(Value::as_str) == Some(PERFORMANCE) {
            self.view = View::Performance;
        }
        self.logical = map.get(CPU_GRAPH).and_then(Value::as_str) == Some(LOGICAL);
        self.widths = Widths::read(map);
    }

    pub fn save(&mut self) -> Result<(), String> {
        let path = self
            .path
            .clone()
            .ok_or("the executable's folder is unknown")?;
        self.other.insert(SPEED.into(), json!(self.speed.key()));
        self.other.insert(
            SORT.into(),
            json!({ SORT_COLUMN: self.sort.column.key(), SORT_DESCENDING: self.sort.descending }),
        );
        self.other.insert(
            GROUPS.into(),
            Value::Array(self.groups.iter().map(write_group).collect()),
        );
        let view = match self.view {
            View::Processes => PROCESSES,
            View::Performance => PERFORMANCE,
        };
        self.other.insert(VIEW.into(), json!(view));
        let graph = if self.logical { LOGICAL } else { OVERALL };
        self.other.insert(CPU_GRAPH.into(), json!(graph));
        let widths = self.widths.write(&self.other);
        self.other.insert(column_widths::KEY.into(), widths);
        let text = serde_json::to_string_pretty(&Value::Object(self.other.clone()))
            .map_err(|e| e.to_string())?;
        let temp = path.with_file_name(format!("{FILE_NAME}.{}.tmp", std::process::id()));
        let written = std::fs::File::create(&temp).and_then(|mut file| {
            file.write_all(format!("{text}\n").as_bytes())?;
            file.sync_all()
        });
        if let Err(e) = written {
            let _ = std::fs::remove_file(&temp);
            return Err(e.to_string());
        }
        std::fs::rename(&temp, &path).map_err(|e| {
            let _ = std::fs::remove_file(&temp);
            e.to_string()
        })
    }
}

fn read_group(v: &Value) -> Option<GroupDef> {
    let json = v.as_object()?.clone();
    let text = |key: &str| v.get(key).and_then(Value::as_str).map(str::to_owned);
    let flag = |key: &str| v.get(key).and_then(Value::as_bool).unwrap_or(false);
    Some(GroupDef {
        name: text("name").unwrap_or_default(),
        field: text("field")
            .and_then(|k| Field::from_key(&k))
            .unwrap_or_default(),
        pattern: text("pattern").unwrap_or_default(),
        case_sensitive: flag("case_sensitive"),
        collapsed: flag("collapsed"),
        json,
    })
}

fn write_group(g: &GroupDef) -> Value {
    let mut map = g.json.clone();
    map.insert("name".into(), json!(g.name));
    map.insert("field".into(), json!(g.field.key()));
    map.insert("pattern".into(), json!(g.pattern));
    map.insert("case_sensitive".into(), json!(g.case_sensitive));
    map.insert("collapsed".into(), json!(g.collapsed));
    Value::Object(map)
}

fn set_aside(path: &Path) -> String {
    // SAFETY: GetLocalTime has no preconditions.
    let t = unsafe { GetLocalTime() };
    let name = format!(
        "settings.invalid-{:04}{:02}{:02}-{:02}{:02}{:02}.json",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond
    );
    match std::fs::rename(path, path.with_file_name(&name)) {
        Ok(()) => format!(
            "Settings could not be read, so defaults are in use. The old file was kept as {name}."
        ),
        Err(e) => format!(
            "Settings could not be read, so defaults are in use. The old file could not be renamed: {e}."
        ),
    }
}
