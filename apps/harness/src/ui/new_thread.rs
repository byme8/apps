use std::path::PathBuf;
use std::time::Instant;

use gpui::{
    App, Bounds, Context, Div, Entity, EventEmitter, Focusable, KeyBinding, Pixels, SharedString,
    Stateful, Subscription, Window, actions, div, prelude::*, px, relative,
};
use ui_kit_gpui::dialog::{backdrop, fade_in, popover_layer};
use ui_kit_gpui::dialog_focus::DialogFocus;
use ui_kit_gpui::filter_list::{FilterItem, FilterList, FilterListEvent};
use ui_kit_gpui::glyph;

pub const WIDTH: f32 = 440.0;
const WIDTH_NEAR: f32 = 288.0;
const FROM_TOP: f32 = 0.16;
const ADD: &str = "Add folder…";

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

pub enum FolderEvent {
    Picked(PathBuf),
    Add,
    Cancelled,
}

pub struct Offered {
    pub path: PathBuf,
    pub name: SharedString,
    pub is_current: bool,
}

pub struct FolderPicker {
    list: Entity<FilterList>,
    folders: Vec<PathBuf>,
    near: Option<Bounds<Pixels>>,
    focus: DialogFocus,
    born: Instant,
    opened: Option<f64>,
    _events: Subscription,
}

impl EventEmitter<FolderEvent> for FolderPicker {}

pub fn centred(
    id: &'static str,
    alpha: f32,
    panel: impl IntoElement,
    window: &Window,
) -> Stateful<Div> {
    let above = window.viewport_size().height * FROM_TOP;
    backdrop(id, alpha, panel).items_start().pt(above)
}

fn items(offered: &[Offered]) -> Vec<FilterItem> {
    let folder = |offered: &Offered| {
        FilterItem::new(offered.name.clone())
            .glyph(glyph::FOLDER)
            .checked(offered.is_current)
            .search(offered.path.display().to_string())
    };
    let add = FilterItem::new(ADD).glyph(glyph::FOLDER_PLUS).search("");
    offered.iter().map(folder).chain([add]).collect()
}

impl FolderPicker {
    pub fn new(
        offered: Vec<Offered>,
        near: Option<Bounds<Pixels>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (hint, width) = match near {
            Some(_) => ("Search folders", WIDTH_NEAR),
            None => ("New thread in…", WIDTH),
        };
        let items = items(&offered);
        let list = cx.new(|cx| {
            FilterList::new(hint, cx)
                .with_width(width)
                .with_items(items, cx)
        });
        let events = cx.subscribe_in(&list, window, |picker, _, event, window, cx| {
            let event = match event {
                FilterListEvent::Chosen(at) => match picker.folders.get(*at) {
                    Some(folder) => FolderEvent::Picked(folder.clone()),
                    None => FolderEvent::Add,
                },
                FilterListEvent::Dismissed => FolderEvent::Cancelled,
                FilterListEvent::Action(_) => return,
            };
            picker.finish(event, window, cx);
        });
        let mut focus = DialogFocus::new(cx);
        let field = list.read(cx).field().focus_handle(cx);
        focus.open(Some(&field), window, cx);
        Self {
            list,
            folders: offered.into_iter().map(|offered| offered.path).collect(),
            near,
            focus,
            born: Instant::now(),
            opened: None,
            _events: events,
        }
    }

    fn finish(&mut self, event: FolderEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.close(window, cx);
        cx.emit(event);
    }
}

impl Render for FolderPicker {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = self.born.elapsed().as_secs_f64();
        let alpha = fade_in(&mut self.opened, true, now, window);
        let panel = self.focus.scope(
            div().flex().flex_col().min_h_0().child(self.list.clone()),
            cx.listener(|picker, _, window, cx| {
                picker.finish(FolderEvent::Cancelled, window, cx);
            }),
        );
        let layer = if self.near.is_some() {
            popover_layer("folder-picker", self.near, alpha, panel, window, cx)
        } else {
            centred("folder-picker", alpha, panel, window)
        };
        div()
            .absolute()
            .top(px(0.0))
            .left(px(0.0))
            .size(relative(1.0))
            .child(layer)
    }
}
