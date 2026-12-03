use std::path::PathBuf;
use std::{fs, io};

use serde::{Deserialize, Serialize};

use crate::audio::DevicePolicy;
use crate::input::{Hotkey, HotkeyAssignments};
use crate::language::Language;

pub const SCHEMA_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Monitoring {
    #[default]
    Active,
    Paused,
}

impl Monitoring {
    pub fn toggled(self) -> Monitoring {
        match self {
            Monitoring::Active => Monitoring::Paused,
            Monitoring::Paused => Monitoring::Active,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LanguageProfile {
    pub hotkey: Hotkey,
    pub vocabulary: Vec<String>,
}

impl Default for LanguageProfile {
    fn default() -> Self {
        LanguageProfile::defaults(Language::Ukrainian)
    }
}

impl LanguageProfile {
    pub fn defaults(language: Language) -> Self {
        let hotkeys = HotkeyAssignments::default();
        let (hotkey, terms): (Hotkey, &[&str]) = match language {
            Language::Ukrainian => (hotkeys.ukrainian, UKRAINIAN_TERMS),
            Language::English => (hotkeys.english, ENGLISH_TERMS),
        };
        LanguageProfile {
            hotkey,
            vocabulary: terms.iter().map(|term| term.to_string()).collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppSettings {
    pub schema_version: u32,
    pub ukrainian: LanguageProfile,
    pub english: LanguageProfile,
    pub monitoring_toggle: Hotkey,
    pub devices: DevicePolicy,
    pub model_id: Option<String>,
    pub monitoring: Monitoring,
    pub start_at_login: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        AppSettings {
            schema_version: SCHEMA_VERSION,
            ukrainian: LanguageProfile::defaults(Language::Ukrainian),
            english: LanguageProfile::defaults(Language::English),
            monitoring_toggle: HotkeyAssignments::default().monitoring_toggle,
            devices: DevicePolicy::default(),
            model_id: None,
            monitoring: Monitoring::Active,
            start_at_login: true,
        }
    }
}

impl AppSettings {
    pub fn profile(&self, language: Language) -> &LanguageProfile {
        match language {
            Language::Ukrainian => &self.ukrainian,
            Language::English => &self.english,
        }
    }

    pub fn profile_mut(&mut self, language: Language) -> &mut LanguageProfile {
        match language {
            Language::Ukrainian => &mut self.ukrainian,
            Language::English => &mut self.english,
        }
    }

    pub fn assignments(&self) -> HotkeyAssignments {
        HotkeyAssignments {
            ukrainian: self.ukrainian.hotkey,
            english: self.english.hotkey,
            monitoring_toggle: self.monitoring_toggle,
        }
    }

    pub fn set_assignments(&mut self, assignments: HotkeyAssignments) {
        self.ukrainian.hotkey = assignments.ukrainian;
        self.english.hotkey = assignments.english;
        self.monitoring_toggle = assignments.monitoring_toggle;
    }

    pub fn load() -> AppSettings {
        fs::read(settings_path())
            .ok()
            .and_then(|bytes| serde_json::from_slice::<AppSettings>(&bytes).ok())
            .map(|mut settings| {
                if !settings.assignments().is_valid() {
                    settings.set_assignments(HotkeyAssignments::default());
                }
                settings
            })
            .unwrap_or_default()
    }

    pub fn save(&self) -> io::Result<()> {
        let path = settings_path();
        let dir = path.parent().expect("settings path has a parent");
        fs::create_dir_all(dir)?;
        let temporary = dir.join(format!("settings.{}.tmp", std::process::id()));
        let json = serde_json::to_vec_pretty(self).map_err(io::Error::other)?;
        fs::write(&temporary, json)?;
        fs::rename(&temporary, &path).inspect_err(|_| {
            let _ = fs::remove_file(&temporary);
        })
    }
}

fn base_dirs() -> directories::BaseDirs {
    directories::BaseDirs::new().expect("the user has a home directory")
}

pub fn config_dir() -> PathBuf {
    base_dirs().config_dir().join("NoBS").join("Whisper")
}

pub fn data_dir() -> PathBuf {
    base_dirs().data_local_dir().join("NoBS").join("Whisper")
}

pub fn settings_path() -> PathBuf {
    config_dir().join("settings.json")
}

const UKRAINIAN_TERMS: &[&str] = &[
    "useEffect",
    "useState",
    "useMemo",
    "useCallback",
    "deploy",
    "deployment",
    "rollback",
    "release",
    "hotfix",
    "pull request",
    "merge",
    "merge conflict",
    "rebase",
    "cherry-pick",
    "commit",
    "branch",
    "checkout",
    "stash",
    "repository",
    "changelog",
    "refactor",
    "code review",
    "linter",
    "build",
    "pipeline",
    "staging",
    "production",
    "endpoint",
    "backend",
    "frontend",
    "migration",
    "feature flag",
    "rate limit",
    "cache",
    "queue",
    "API",
    "SDK",
    "CLI",
    "SQL",
    "JSON",
    "REST",
    "gRPC",
    "TypeScript",
    "Rust",
    "Docker",
    "Kubernetes",
    "Postgres",
    "Redis",
    "nginx",
    "GitHub",
    "Slack",
    "Figma",
];

const ENGLISH_TERMS: &[&str] = &[
    "whisper.cpp",
    "Core ML",
    "Metal",
    "Vulkan",
    "gpui",
    "Anthropic",
    "Claude",
    "NoBS",
];
