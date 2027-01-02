use std::path::PathBuf;

use crate::link::change::Appearance;
use crate::repository::GitApp;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum WindowName {
    Main,
    Settings,
    Console,
}

impl WindowName {
    pub const ALL: [Self; 3] = [Self::Main, Self::Settings, Self::Console];

    pub fn label(self) -> &'static str {
        match self {
            Self::Main => "main",
            Self::Settings => "settings",
            Self::Console => "console",
        }
    }

    pub fn document(self) -> &'static str {
        match self {
            Self::Main => "index.html",
            Self::Settings => "settings.html",
            Self::Console => "console.html",
        }
    }

    pub fn of_label(label: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|name| name.label() == label)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum QuitBy {
    User,
    System,
}

pub struct Question {
    pub title: String,
    pub text: String,
    pub confirm: String,
}

pub type Then<T> = Box<dyn FnOnce(T) + std::marker::Send>;

pub trait Host: std::marker::Send {
    fn wear(&self, appearance: Appearance);
    fn come_forward(&self, window: WindowName);
    fn copy(&self, text: String);
    fn copy_secret(&self, text: String) {
        self.copy(text);
    }
    fn paste(&self, window: WindowName);
    fn choose_folder(&self, window: WindowName, then: Then<Option<PathBuf>>);
    fn copied_files(&self, then: Then<Vec<PathBuf>>);
    fn open_outside(&self, url: String);
    fn open_folder(&self, folder: PathBuf);
    fn open_changes(&self, app: GitApp);
    fn open(&self, window: WindowName);
    fn close(&self, window: WindowName);
    fn ask(&self, question: Question, then: Then<bool>);
    fn stop_asking(&self);
    fn refuse_quit(&self);
    fn quit(&self, by: QuitBy);
}
