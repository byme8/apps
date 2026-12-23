mod view;

use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

use gpui::{
    App, Bounds, Context, DismissEvent, Entity, EventEmitter, Focusable, KeyBinding,
    PathPromptOptions, Pixels, Subscription, Window, actions, prelude::*,
};
use ui_kit_gpui::dialog_focus::DialogFocus;
use ui_kit_gpui::filter_list::{FilterItem, FilterList, FilterListEvent, FooterAction};
use ui_kit_gpui::glyph;
use ui_kit_gpui::menu::{ContextMenu, MenuItem};
use ui_kit_gpui::theme::space;

use super::sidebar::model::folder_name;
use crate::harness::{Harness, HarnessState};

const WIDTH: f32 = 520.0;
const BORDERS: f32 = 2.0;
const CHOOSE: &str = "Choose folder…";

pub const NEW_THREAD_TIP: &str = if cfg!(target_os = "macos") {
    "New thread (Cmd+N)"
} else {
    "New thread (Ctrl+N)"
};

actions!(harness_new_thread, [OpenNewThread]);

pub fn bind_keys(cx: &mut App) {
    let key = if cfg!(target_os = "macos") {
        "cmd-n"
    } else {
        "ctrl-n"
    };
    cx.bind_keys([KeyBinding::new(key, OpenNewThread, None)]);
}

pub enum NewThreadEvent {
    Start { harness: String, folder: PathBuf },
    OpenSettings,
    Cancelled,
}

pub struct NewThread {
    list: Entity<FilterList>,
    recent: Vec<PathBuf>,
    added: Vec<PathBuf>,
    folders: Vec<PathBuf>,
    harnesses: Vec<Harness>,
    chosen: Option<String>,
    focus: DialogFocus,
    anchor: Rc<Cell<Option<Bounds<Pixels>>>>,
    menu: Option<(Entity<ContextMenu>, Subscription)>,
    born: Instant,
    opened: Option<f64>,
    _list_events: Subscription,
    _list_changes: Subscription,
}

impl EventEmitter<NewThreadEvent> for NewThread {}

fn is_ready(harness: &Harness) -> bool {
    matches!(harness.state, HarnessState::Ready { .. })
}

impl NewThread {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let list = cx.new(|cx| {
            FilterList::new("Filter folders", cx)
                .with_width(WIDTH - 2.0 * space::DIALOG_PAD - BORDERS)
                .with_empty("No folders to show. Choose one below.")
                .with_footer(vec![FooterAction::new(glyph::FOLDER_OPEN, CHOOSE)])
        });
        let events = cx.subscribe(&list, |this, _, event: &FilterListEvent, cx| {
            if let FilterListEvent::Action(_) = event {
                this.choose_folder(cx);
            }
        });
        let changes = cx.observe(&list, |_, _, cx| cx.notify());
        let mut focus = DialogFocus::new(cx);
        let field = list.read(cx).field().focus_handle(cx);
        focus.open(Some(&field), window, cx);
        Self {
            list,
            recent: Vec::new(),
            added: Vec::new(),
            folders: Vec::new(),
            harnesses: Vec::new(),
            chosen: None,
            focus,
            anchor: Rc::default(),
            menu: None,
            born: Instant::now(),
            opened: None,
            _list_events: events,
            _list_changes: changes,
        }
    }

    pub fn show(
        &mut self,
        recent: Vec<PathBuf>,
        harnesses: Vec<Harness>,
        last: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let offered = |id: &String| harnesses.iter().any(|harness| harness.id == *id);
        self.chosen = self
            .chosen
            .take()
            .filter(offered)
            .or(last.filter(offered))
            .or_else(|| {
                let ready = harnesses.iter().find(|harness| is_ready(harness));
                ready.or(harnesses.first()).map(|first| first.id.clone())
            });
        self.recent = recent;
        self.harnesses = harnesses;
        self.list_folders(cx);
        cx.notify();
    }

    fn list_folders(&mut self, cx: &mut Context<Self>) {
        let mut folders = self.added.clone();
        for folder in &self.recent {
            if !folders.contains(folder) {
                folders.push(folder.clone());
            }
        }
        let items: Vec<FilterItem> = folders
            .iter()
            .map(|folder| {
                let path = folder.display().to_string();
                FilterItem::new(folder_name(folder))
                    .detail(path.clone())
                    .search(path)
            })
            .collect();
        self.folders = folders;
        self.list.update(cx, |list, cx| list.set_items(items, cx));
    }

    fn choose_folder(&mut self, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Choose folder".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = picked.await else {
                return;
            };
            let Some(folder) = paths.into_iter().next() else {
                return;
            };
            let _ = this.update(cx, |dialog, cx| dialog.add_folder(folder, cx));
        })
        .detach();
    }

    fn add_folder(&mut self, folder: PathBuf, cx: &mut Context<Self>) {
        self.added.retain(|added| *added != folder);
        self.added.insert(0, folder);
        let field = self.list.read(cx).field().clone();
        field.update(cx, |field, cx| field.set_text("", cx));
        self.list_folders(cx);
        self.list.update(cx, |list, cx| list.select_first(cx));
    }

    fn harness(&self) -> Option<&Harness> {
        let id = self.chosen.as_ref()?;
        self.harnesses.iter().find(|harness| harness.id == *id)
    }

    fn answer(&self, cx: &App) -> Option<(String, PathBuf)> {
        let harness = self.harness().filter(|harness| is_ready(harness))?;
        let folder = self.folders.get(self.list.read(cx).selected()?)?;
        Some((harness.id.clone(), folder.clone()))
    }

    fn finish(&mut self, event: NewThreadEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.close(window, cx);
        cx.emit(event);
    }

    fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((harness, folder)) = self.answer(cx) {
            self.finish(NewThreadEvent::Start { harness, folder }, window, cx);
        }
    }

    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.finish(NewThreadEvent::Cancelled, window, cx);
    }

    fn open_harnesses(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(anchor) = self.anchor.get() else {
            return;
        };
        let dialog = cx.weak_entity();
        let item = |harness: &Harness| {
            let (dialog, id) = (dialog.clone(), harness.id.clone());
            MenuItem::action(harness.name.clone(), true, move |_, cx| {
                let _ = dialog.update(cx, |dialog, cx| {
                    dialog.chosen = Some(id.clone());
                    cx.notify();
                });
            })
            .checked(self.chosen.as_ref() == Some(&harness.id))
        };
        let items: Vec<MenuItem> = self.harnesses.iter().map(item).collect();
        let menu = cx.new(|cx| ContextMenu::anchored_to(anchor, items, window, cx));
        let closed = cx.subscribe(&menu, |dialog, _, _: &DismissEvent, cx| {
            dialog.menu = None;
            cx.notify();
        });
        self.menu = Some((menu, closed));
        cx.notify();
    }
}
