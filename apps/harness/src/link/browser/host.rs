use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use flume::Sender;

use super::door::{Door, OpenWindows};
use super::drags;
use crate::desk::{Host, Note, Question, QuitBy, Then, WindowName, aside};
use crate::link::change::Appearance;
use crate::repository::GitApp;

const FOLDER: &str = "folder";
const ANSWER: &str = "answer ";
const CLOSED: &str = "closed ";
const COPIED: &str = "copied";

type Chosen = Then<Option<PathBuf>>;
type Desk = Arc<OnceLock<Sender<Note>>>;
type Copied = Then<Vec<PathBuf>>;

struct Waiting<T>(Arc<Mutex<Option<T>>>);

impl<T> Clone for Waiting<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T> Default for Waiting<T> {
    fn default() -> Self {
        Self(Arc::default())
    }
}

impl<T> Waiting<T> {
    fn swap(&self, then: Option<T>) -> Option<T> {
        let mut waiting = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        std::mem::replace(&mut waiting, then)
    }
}

pub struct NoWindow {
    ends: Sender<()>,
    choice: Waiting<Chosen>,
    copied: Waiting<Copied>,
    question: Waiting<Then<bool>>,
    windows: OpenWindows,
    door: Door,
    desk: Desk,
}

pub struct Input {
    ends: Sender<()>,
    choice: Waiting<Chosen>,
    copied: Waiting<Copied>,
    question: Waiting<Then<bool>>,
    windows: OpenWindows,
    desk: Desk,
}

pub fn say(line: &str) {
    let mut output = std::io::stdout();
    let _ = writeln!(output, "{line}").and_then(|()| output.flush());
}

fn chosen(line: &str) -> Option<Option<PathBuf>> {
    let folder = line.strip_prefix(FOLDER)?;
    if folder.is_empty() {
        return Some(None);
    }
    folder
        .strip_prefix(' ')
        .map(|path| Some(PathBuf::from(path)))
}

fn copied(line: &str) -> Option<Vec<PathBuf>> {
    let files = line.strip_prefix(COPIED)?;
    let files: serde_json::Value = serde_json::from_str(files).ok()?;
    serde_json::from_value(files["files"].clone()).ok()
}

fn tell(desk: &Desk, note: Note) {
    if let Some(desk) = desk.get() {
        let _ = desk.send(note);
    }
}

fn shut(windows: &OpenWindows, desk: &Desk, window: WindowName) {
    if window != WindowName::Main && windows.remove(window) {
        tell(desk, Note::Closed { window });
    }
}

impl Input {
    pub fn follow(self, desk: Sender<Note>) {
        let _ = self.desk.set(desk);
        aside("harness-input", move || {
            for line in std::io::stdin().lock().lines().map_while(Result::ok) {
                self.hear(&line);
            }
            let _ = self.ends.send(());
        });
    }

    fn hear(&self, line: &str) {
        if let Some(folder) = chosen(line) {
            if let Some(then) = self.choice.swap(None) {
                then(folder);
            }
        } else if let Some(files) = copied(line) {
            if let Some(then) = self.copied.swap(None) {
                then(files);
            }
        } else if let Some(words) = line.strip_prefix(ANSWER) {
            if let Some(then) = self.question.swap(None) {
                then(words == "yes");
            }
        } else if let Some(name) = line.strip_prefix(CLOSED) {
            if let Some(window) = WindowName::of_label(name) {
                shut(&self.windows, &self.desk, window);
            }
        } else if let Some(note) = drags::note_of(line) {
            tell(&self.desk, note);
        }
    }
}

impl NoWindow {
    pub fn new(ends: Sender<()>, windows: OpenWindows, door: Door) -> Self {
        Self {
            ends,
            choice: Waiting::default(),
            copied: Waiting::default(),
            question: Waiting::default(),
            windows,
            door,
            desk: Desk::default(),
        }
    }

    pub fn input(&self) -> Input {
        Input {
            ends: self.ends.clone(),
            choice: self.choice.clone(),
            copied: self.copied.clone(),
            question: self.question.clone(),
            windows: self.windows.clone(),
            desk: self.desk.clone(),
        }
    }
}

impl Host for NoWindow {
    fn wear(&self, _: Appearance) {}

    fn come_forward(&self, window: WindowName) {
        match window {
            WindowName::Main => say("come_forward"),
            further => say(&format!("come_forward {}", further.label())),
        }
    }

    fn copy(&self, text: String) {
        say(&format!("copy {text}"));
    }

    fn paste(&self, _: WindowName) {
        say("paste");
    }

    fn choose_folder(&self, _: WindowName, then: Chosen) {
        if let Some(earlier) = self.choice.swap(Some(then)) {
            earlier(None);
        }
        say("choose folder");
    }

    fn copied_files(&self, then: Copied) {
        if let Some(earlier) = self.copied.swap(Some(then)) {
            earlier(Vec::new());
        }
        say("copied files");
    }

    fn open_outside(&self, url: String) {
        say(&format!("open outside {url}"));
    }

    fn open_folder(&self, folder: PathBuf) {
        say(&format!("open folder {}", folder.display()));
    }

    fn open_changes(&self, _: GitApp) {
        say("open changes");
    }

    fn open(&self, window: WindowName) {
        if self.windows.add(window) {
            let address = self.door.address_of(window);
            say(&format!("open {} {address}", window.label()));
        } else {
            self.come_forward(window);
        }
    }

    fn close(&self, window: WindowName) {
        say(&format!("close {}", window.label()));
        shut(&self.windows, &self.desk, window);
    }

    fn ask(&self, question: Question, then: Then<bool>) {
        self.question.swap(Some(then));
        let Question {
            title,
            text,
            confirm,
        } = question;
        say(&format!(
            "ask {title} | {} | {confirm}, Cancel",
            text.replace('\n', " ")
        ));
    }

    fn stop_asking(&self) {
        say("stop asking");
    }

    fn refuse_quit(&self) {
        say("refuse_quit");
    }

    fn quit(&self, _: QuitBy) {
        let _ = self.ends.send(());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_names_a_folder_or_says_that_none_was_chosen() {
        let path = PathBuf::from("/tmp/my work");
        assert_eq!(chosen("folder /tmp/my work"), Some(Some(path)));
        assert_eq!(chosen("folder"), Some(None));
        assert_eq!(chosen("folders"), None);
        assert_eq!(copied("copied files"), None);
        let files = r#"copied {"files":["/tmp/a b.txt"]}"#;
        assert_eq!(copied(files), Some(vec![PathBuf::from("/tmp/a b.txt")]));
        assert_eq!(chosen(""), None);
    }
}
