use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use crate::instance::OPEN_ELSEWHERE;

const TITLE: &str = "Harness was not started";
const MEGABYTE: u64 = 1_000_000;
const FREE_SPACE: &str = "Free some space and start Harness again.";
const QUIT_OTHERS: &str = "Quit every Harness that is open and start it again.";

#[derive(Debug)]
pub enum Refusal {
    NoRoom { needed: u64, free: u64 },
    Full,
    Unreadable { name: PathBuf, error: io::Error },
    NotCopied { name: PathBuf, error: io::Error },
    Strange { name: PathBuf, folder: PathBuf },
    InTheWay(PathBuf),
    NoPlace(PathBuf),
    Changed,
    NotHeld(String),
}

fn named(name: &Path) -> String {
    if name.as_os_str().is_empty() {
        "the folder of Harness".to_string()
    } else {
        format!("“{}”", name.display())
    }
}

impl Refusal {
    pub fn of_copy(name: &Path, error: io::Error) -> Self {
        match error.kind() {
            ErrorKind::StorageFull | ErrorKind::QuotaExceeded => Self::Full,
            _ => Self::NotCopied {
                name: name.to_path_buf(),
                error,
            },
        }
    }

    pub fn of_mark(error: io::Error) -> Self {
        Self::of_copy(Path::new(super::MARK), error)
    }

    fn reason(&self) -> String {
        match self {
            Self::NoRoom { needed, free } => format!(
                "it needs {} MB and {} MB are free",
                needed.div_ceil(MEGABYTE),
                free / MEGABYTE
            ),
            Self::Full => "the disk is full".to_string(),
            Self::Unreadable { name, error } => {
                format!("{} could not be read: {error}", named(name))
            }
            Self::NotCopied { name, error } => {
                format!("{} could not be copied: {error}", named(name))
            }
            Self::Strange { name, .. } => {
                format!("{} is neither a file nor a folder", named(name))
            }
            Self::InTheWay(path) => format!("{} is in the way", named(path)),
            Self::NoPlace(path) => format!("{} has no folder beside it", named(path)),
            Self::Changed => "the folder of Harness changed meanwhile".to_string(),
            Self::NotHeld(note) if note == OPEN_ELSEWHERE => {
                "Harness is already open but does not answer".to_string()
            }
            Self::NotHeld(_) => "the folder of Harness cannot be written".to_string(),
        }
    }

    fn advice(&self) -> String {
        match self {
            Self::NoRoom { .. } | Self::Full => FREE_SPACE.to_string(),
            Self::Changed => QUIT_OTHERS.to_string(),
            Self::NotHeld(note) if note == OPEN_ELSEWHERE => QUIT_OTHERS.to_string(),
            Self::Strange { folder, .. } => format!(
                "Move it out of “{}” and start Harness again.",
                folder.display()
            ),
            Self::InTheWay(_) => "Move it away and start Harness again.".to_string(),
            Self::Unreadable { .. }
            | Self::NotCopied { .. }
            | Self::NoPlace(_)
            | Self::NotHeld(_) => "Start Harness again when that is settled.".to_string(),
        }
    }

    pub fn text(&self) -> String {
        format!(
            "Before its first start this version keeps a copy of your threads, and that was not possible: {}. Nothing was changed. {}",
            self.reason().trim_end_matches('.'),
            self.advice()
        )
    }

    pub fn tell(&self, is_quiet: bool) {
        let text = self.text();
        eprintln!("{TITLE}\n{text}");
        #[cfg(target_os = "macos")]
        if !is_quiet {
            crate::macos::notice::show(TITLE, &text);
        }
        #[cfg(not(target_os = "macos"))]
        let _ = is_quiet;
    }
}
