use std::time::{Duration, Instant};

use gpui::{
    Bounds, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, Point,
    TestAppContext, VisualTestContext, px, size,
};
use serde_json::Value;
use ui_kit_gpui::inspect::{self, InspectEntry};

use super::fixture::Folder;
use super::hand::Hand;
use super::isolate;
use crate::args::Args;
use crate::thread::ThreadId;
use crate::ui::shell::Shell;

pub const SECONDARY: &str = if cfg!(target_os = "macos") {
    "cmd"
} else {
    "ctrl"
};

const LONGEST_WAIT: Duration = Duration::from_secs(20);
const STEP: Duration = Duration::from_millis(50);
const BREATH: Duration = Duration::from_millis(10);
const FRAMES: usize = 3;

pub struct App {
    pub cx: &'static mut VisualTestContext,
    pub hand: Hand,
}

fn open(cx: &TestAppContext, folder: &Folder) -> App {
    cx.executor().allow_parking();
    let args = Args {
        folder: None,
        data: folder.data(),
        server: Vec::new(),
        has_console: false,
        hold: None,
    };
    let (events, incoming) = flume::unbounded();
    let (window, commands) = cx.update(|cx| {
        crate::open_windows(args, cx);
        let shell = cx.windows().first().and_then(|w| w.downcast::<Shell>());
        let shell = shell.expect("Harness's own window");
        let commands = shell.update(cx, |shell, _, cx| shell.connect_by_hand(incoming, cx));
        (shell, commands.expect("a shell to connect"))
    });
    let mut app = App {
        cx: VisualTestContext::from_window(window.into(), cx).into_mut(),
        hand: Hand::new(commands, events),
    };
    app.wait("no list of threads", |app| {
        app.shell(|shell| shell.is_listed())
    });
    app.resize(1300.0, 800.0);
    app
}

pub fn launch(cx: &TestAppContext, folder: &Folder) -> App {
    isolate();
    cx.update(crate::setup);
    open(cx, folder)
}

impl Drop for App {
    fn drop(&mut self) {
        self.cx.cx.update(|cx| {
            for window in cx.windows() {
                let _ = window.update(cx, |_, window, _| window.remove_window());
            }
        });
        self.cx.run_until_parked();
    }
}

impl App {
    pub fn restart(self, cx: &TestAppContext, folder: &Folder) -> App {
        drop(self);
        open(cx, folder)
    }

    pub fn shell<R>(&mut self, f: impl FnOnce(&mut Shell) -> R) -> R {
        let shell = self.cx.update(|window, _| window.window_handle());
        let shell = shell.downcast::<Shell>().expect("Harness's own window");
        shell
            .update(self.cx, |shell, _, _| f(shell))
            .expect("a shell that is open")
    }

    pub fn resize(&mut self, width: f32, height: f32) {
        self.cx.simulate_resize(size(px(width), px(height)));
        self.settle();
    }

    fn rest(&mut self) {
        self.cx.run_until_parked();
        self.shell(|shell| shell.flush_conversations());
        self.cx.run_until_parked();
    }

    pub fn settle(&mut self) {
        self.rest();
        while self.hand.answer() {
            self.rest();
        }
        for _ in 0..FRAMES {
            self.cx.update(|window, cx| {
                window.simulate_next_frame(cx);
                window.refresh();
                window.draw(cx).clear(cx);
            });
            self.cx.run_until_parked();
        }
    }

    pub fn pass(&mut self, time: Duration) {
        self.cx.executor().advance_clock(time);
        self.settle();
    }

    pub fn wait(&mut self, what: &str, mut is_so: impl FnMut(&mut Self) -> bool) {
        let started = Instant::now();
        while !is_so(self) {
            let waited = started.elapsed();
            assert!(waited < LONGEST_WAIT, "{what} in\n{}", self.shown());
            std::thread::sleep(BREATH);
            self.pass(STEP);
        }
    }

    pub fn entries(&mut self) -> Vec<InspectEntry> {
        self.settle();
        self.cx.update(|_, cx| inspect::entries(cx).to_vec())
    }

    pub fn shown(&mut self) -> String {
        let entries = self.entries().into_iter().filter(is_visible);
        let names: Vec<String> = entries.map(|entry| entry.name.to_string()).collect();
        names.join("\n")
    }

    pub fn find(&mut self, name: &str) -> Option<InspectEntry> {
        let entries = self.entries();
        entries
            .into_iter()
            .rfind(|entry| entry.name == name && is_visible(entry))
    }

    pub fn shows(&mut self, name: &str) -> bool {
        self.find(name).is_some()
    }

    pub fn place(&mut self, name: &str) -> Point<Pixels> {
        match self.find(name) {
            Some(entry) => entry.bounds.intersect(&entry.clip).center(),
            None => panic!("there is no {name} in\n{}", self.shown()),
        }
    }

    pub fn click(&mut self, name: &str) {
        let at = self.place(name);
        self.click_at(at, 1);
    }

    pub fn double_click(&mut self, name: &str) {
        let at = self.place(name);
        self.click_at(at, 1);
        self.click_at(at, 2);
    }

    pub fn click_at(&mut self, position: Point<Pixels>, click_count: usize) {
        let modifiers = Modifiers::none();
        let button = MouseButton::Left;
        self.cx
            .simulate_mouse_move(position, None::<MouseButton>, modifiers);
        self.cx.simulate_event(MouseDownEvent {
            position,
            modifiers,
            button,
            click_count,
            first_mouse: false,
        });
        self.cx.simulate_event(MouseUpEvent {
            position,
            modifiers,
            button,
            click_count,
        });
        self.settle();
    }

    pub fn press(&mut self, keys: &str) {
        self.settle();
        self.cx.simulate_keystrokes(keys);
        self.settle();
    }

    pub fn type_text(&mut self, text: &str) {
        self.settle();
        for typed in text.chars() {
            let typed = Keystroke {
                modifiers: Modifiers::none(),
                key: typed.to_lowercase().to_string(),
                key_char: Some(typed.to_string()),
            };
            self.cx.update(|window, cx| {
                window.dispatch_keystroke(typed, cx);
            });
        }
        self.settle();
    }

    pub fn field(&mut self, label: &str) -> Option<String> {
        let start = format!("text field \"{label}\" = \"");
        let entries = self.entries();
        let mut names = entries.iter().filter(|entry| is_visible(entry));
        names.find_map(|entry| {
            let text = entry.name.strip_prefix(&start)?.strip_suffix('"')?;
            Some(text.to_string())
        })
    }

    pub fn message(&mut self) -> String {
        self.field("Message").expect("the message box")
    }

    pub fn update(&mut self, thread: u64, update: Value) {
        self.hand.update(ThreadId(thread), update);
        self.settle();
    }

    pub fn bounds(&mut self, selector: &str) -> Option<Bounds<Pixels>> {
        self.settle();
        let selector: &'static str = Box::leak(selector.to_owned().into_boxed_str());
        self.cx.debug_bounds(selector)
    }

    pub fn spells(&mut self, selector: &str) -> bool {
        self.bounds(selector).is_some()
    }
}

pub fn is_visible(entry: &InspectEntry) -> bool {
    entry.clip.contains(&entry.bounds.center())
}
