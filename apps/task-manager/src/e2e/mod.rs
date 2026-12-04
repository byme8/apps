mod charts;
mod ending;
mod fixture;
mod groups;
mod header;
mod pid;
mod watching;

use std::sync::{Arc, Once};

use gpui::{
    App as GpuiApp, Bounds, Entity, Modifiers, MouseButton, Pixels, Point, TestAppContext,
    VisualTestContext, px, size,
};

#[cfg(not(debug_assertions))]
compile_error!("e2e tests need a debug build: gpui's debug_selector is a no-op in release");

use crate::effects::Boot;
use crate::model::{Row, RowKey, Section};
use crate::sample::Snapshot;
use crate::sample::script::Script;
use crate::settings::{Settings, Speed};
use crate::shell::{self, Shell};
use crate::{keys, theme};
use fixture::{Folder, Recorder};

const WINDOW: (f32, f32) = (1280.0, 900.0);

fn isolate_from_shell() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        fixture::remove_abandoned();
        // SAFETY: every e2e test calls this before it touches gpui, and `call_once` blocks the other
        // callers until the removal is done, so no platform code reads the environment concurrently.
        // On Windows `remove_var` is always sound.
        unsafe {
            std::env::remove_var(shell::EXIT_AFTER_FIRST_FRAME);
            std::env::remove_var(ui_kit_gpui::inspect::REPORT_VARIABLE);
        }
    });
}

fn in_window(b: Bounds<Pixels>) -> bool {
    b.left() >= px(0.0)
        && b.top() >= px(0.0)
        && b.right() <= px(WINDOW.0)
        && b.bottom() <= px(WINDOW.1)
}

pub struct App {
    cx: &'static mut VisualTestContext,
    view: Entity<Shell>,
    script: Script,
    pub effects: Arc<Recorder>,
}

pub fn launch(cx: &mut TestAppContext, folder: &Folder, first: Snapshot) -> App {
    isolate_from_shell();
    cx.update(|cx| {
        theme::install(cx);
        ui_kit_gpui::bind_keys(cx);
        keys::bind(cx);
    });
    open(cx, folder, first)
}

fn open(cx: &mut TestAppContext, folder: &Folder, first: Snapshot) -> App {
    let (settings, notice) = Settings::load_in(Some(folder.path()));
    let (sampler, results, script) = Script::start(settings.speed != Speed::Paused);
    let effects = Arc::new(Recorder::default());
    let boot = Boot {
        elevated: false,
        settings,
        notice,
        sampler,
        results,
        effects: effects.clone(),
        scripted_clock: false,
    };
    let window = cx.open_window(size(px(WINDOW.0), px(WINDOW.1)), move |window, cx| {
        Shell::new(boot, window, cx)
    });
    let view = window.root(cx).unwrap();
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    let mut app = App {
        cx,
        view,
        script,
        effects,
    };
    app.push(first);
    app
}

impl App {
    pub fn restart(self, cx: &mut TestAppContext, folder: &Folder, first: Snapshot) -> App {
        self.cx.update(|window, _| window.remove_window());
        self.cx.run_until_parked();
        open(cx, folder, first)
    }

    pub fn push(&mut self, snapshot: Snapshot) {
        self.script.push(snapshot);
        self.frame();
    }

    pub fn press(&mut self, keys: &str) {
        self.cx.simulate_keystrokes(keys);
        self.cx.run_until_parked();
    }

    pub fn type_text(&mut self, text: &str) {
        self.cx.simulate_input(text);
        self.cx.run_until_parked();
    }

    fn frame(&mut self) {
        self.view.update(self.cx, |_, cx| cx.notify());
        self.cx.run_until_parked();
    }

    pub fn read<R>(&mut self, f: impl FnOnce(&Shell, &GpuiApp) -> R) -> R {
        self.view.update(self.cx, |shell, cx| f(shell, cx))
    }

    pub fn bounds(&mut self, selector: &str) -> Option<Bounds<Pixels>> {
        self.frame();
        let selector: &'static str = Box::leak(selector.to_owned().into_boxed_str());
        self.cx.debug_bounds(selector)
    }

    fn on_screen(&mut self, selector: &str) -> Point<Pixels> {
        let b = self
            .bounds(selector)
            .unwrap_or_else(|| panic!("nothing rendered for {selector:?}"));
        assert!(in_window(b), "{selector:?} at {b:?} is outside the window");
        b.center()
    }

    pub fn click(&mut self, selector: &str) {
        self.click_with(selector, Modifiers::none());
    }

    pub fn click_with(&mut self, selector: &str, modifiers: Modifiers) {
        let at = self.on_screen(selector);
        self.cx.simulate_click(at, modifiers);
        self.cx.run_until_parked();
    }

    pub fn right_click(&mut self, selector: &str) {
        let at = self.on_screen(selector);
        self.right_click_at(at);
    }

    pub fn right_click_inside(&mut self, selector: &str, x: f32, y: f32) {
        self.on_screen(selector);
        let b = self.bounds(selector).unwrap_or_default();
        let at = b.origin + gpui::point(b.size.width * x, b.size.height * y);
        self.cx
            .simulate_mouse_move(at, None::<MouseButton>, Modifiers::none());
        self.frame();
        self.right_click_at(at);
    }

    fn right_click_at(&mut self, at: Point<Pixels>) {
        let none = Modifiers::none();
        self.cx.simulate_mouse_down(at, MouseButton::Right, none);
        self.cx.simulate_mouse_up(at, MouseButton::Right, none);
        self.cx.run_until_parked();
    }

    pub fn group(&mut self, name: &str) -> String {
        let id = self.read(|s, _| {
            s.model
                .groups
                .iter()
                .find(|g| g.def.name == name)
                .map(|g| g.id)
        });
        let id = id.unwrap_or_else(|| panic!("no group named {name}"));
        RowKey::Header(Section::Group(id)).selector()
    }

    pub fn groups(&mut self) -> Vec<String> {
        self.read(|s, _| s.model.groups.iter().map(|g| g.def.name.clone()).collect())
    }

    fn describe(s: &Shell, i: usize) -> String {
        match s.model.rows[i] {
            row @ (Row::Hint | Row::Note) => s.note_text(row).to_owned(),
            Row::Header { section, .. } => {
                let (name, count, _) = s.section_label(section);
                format!("{name}: {count}")
            }
            Row::Process { row, .. } => {
                let p = &s.model.tree.nodes[row.node];
                format!("{}{} {}", "  ".repeat(row.depth), p.name, p.id.pid)
            }
        }
    }

    pub fn section(&mut self, name: &str) -> Vec<String> {
        let found = self.read(|s, _| {
            let rows = &s.model.rows;
            let header = |i: usize| matches!(rows[i], Row::Header { .. });
            let start = (0..rows.len())
                .find(|&i| header(i) && Self::describe(s, i).starts_with(&format!("{name}: ")))?;
            let end = (start + 1..rows.len())
                .find(|&i| header(i))
                .unwrap_or(rows.len());
            Some(
                (start..end)
                    .map(|i| (Self::describe(s, i), s.model.key_at(i)))
                    .collect::<Vec<_>>(),
            )
        });
        let found = found.unwrap_or_else(|| panic!("no section named {name}"));
        for (text, key) in &found {
            if let Some(key) = key {
                assert!(
                    self.bounds(&key.selector()).is_some_and(in_window),
                    "the row {text:?} is in the model but not on screen"
                );
            }
        }
        found.into_iter().map(|(text, _)| text).collect()
    }

    pub fn cursor(&mut self) -> Option<String> {
        self.read(|s, _| s.model.selected_index().map(|i| Self::describe(s, i)))
    }

    pub fn status(&mut self) -> String {
        self.read(|s, _| s.status_line().0.to_string())
    }

    pub fn end_dialog(&mut self) -> Option<(String, Vec<String>)> {
        let shown = self.read(|s, _| {
            s.ending.as_ref().map(|c| {
                let items = c.targets.iter().map(|t| format!("{} {}", t.name, t.id.pid));
                (c.title.clone(), items.collect())
            })
        });
        assert_eq!(
            shown.is_some(),
            self.bounds("end-confirm").is_some(),
            "the rendered end dialog disagrees with the state {shown:?}"
        );
        shown
    }

    pub fn shell<R>(&mut self, f: impl FnOnce(&Shell) -> R) -> R {
        self.read(|s, _| f(s))
    }
}
