use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use objc2::MainThreadMarker;

use crate::desk::{Host, Question, QuitBy, Then, WindowName};
use crate::link::change::Appearance;
use crate::link::window::host::WindowHost;
use crate::macos::ask;
use crate::repository::GitApp;

type Asked<T> = Arc<Mutex<Option<Then<T>>>>;

fn of(window: WindowName) -> String {
    match window {
        WindowName::Main => String::new(),
        further => format!("{} ", further.label()),
    }
}

#[derive(Clone, Default)]
pub struct Asking {
    folder: Asked<Option<PathBuf>>,
    question: Asked<bool>,
}

pub struct HiddenHost {
    pub host: WindowHost,
    pub asking: Asking,
}

fn keep<T>(asked: &Asked<T>, then: Then<T>) {
    if let Ok(mut asked) = asked.lock() {
        *asked = Some(then);
    }
}

fn answer<T>(asked: &Asked<T>, with: T) {
    let then = asked.lock().ok().and_then(|mut asked| asked.take());
    if let Some(then) = then {
        then(with);
    }
}

impl Asking {
    pub fn folder_chosen(&self, path: &str) {
        answer(&self.folder, (!path.is_empty()).then(|| path.into()));
    }

    pub fn answered(&self, words: &str) {
        answer(&self.question, words == "yes");
    }
}

impl Host for HiddenHost {
    fn wear(&self, appearance: Appearance) {
        self.host.wear(appearance);
    }

    fn come_forward(&self, window: WindowName) {
        println!("{}come forward", of(window));
    }

    fn copy(&self, text: String) {
        println!("copy {text}");
    }

    fn paste(&self, _: WindowName) {
        println!("paste");
    }

    fn choose_folder(&self, _: WindowName, then: Then<Option<PathBuf>>) {
        keep(&self.asking.folder, then);
        println!("choose folder");
    }

    fn copied_files(&self, then: Then<Vec<PathBuf>>) {
        self.host.copied_files(then);
    }

    fn open_outside(&self, url: String) {
        println!("open outside {url}");
    }

    fn open_folder(&self, folder: PathBuf) {
        println!("open folder {}", folder.display());
    }

    fn open_changes(&self, _: GitApp) {
        println!("open changes");
    }

    fn open(&self, window: WindowName) {
        if self.host.has(window) {
            self.come_forward(window);
        } else {
            self.host.open(window);
        }
    }

    fn close(&self, window: WindowName) {
        self.host.close(window);
    }

    fn ask(&self, question: Question, then: Then<bool>) {
        keep(&self.asking.question, then);
        let _ = self.host.app.run_on_main_thread(move || {
            let Some(main) = MainThreadMarker::new() else {
                return;
            };
            let alert = ask::alert(main, &question);
            let buttons = alert.buttons();
            let buttons = buttons.iter().map(|button| button.title().to_string());
            let buttons: Vec<String> = buttons.collect();
            let (title, text) = (alert.messageText(), alert.informativeText());
            let text = text.to_string().replace('\n', " ");
            println!("ask {title} | {text} | {}", buttons.join(", "));
        });
    }

    fn stop_asking(&self) {
        println!("stop asking");
    }

    fn refuse_quit(&self) {
        println!("refuse quit");
        self.host.refuse_quit();
    }

    fn quit(&self, by: QuitBy) {
        println!("quit {by:?}");
        self.host.quit(by);
    }
}
