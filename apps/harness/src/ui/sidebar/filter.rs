use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui::{
    AnyElement, Bounds, Context, Entity, FocusHandle, Pixels, SharedString, Subscription, Window,
    anchored, canvas, deferred, div, point, prelude::*, px,
};
use ui_kit_gpui::dialog::popover_layer;
use ui_kit_gpui::filter_list::{FilterItem, FilterList, FilterListEvent, FilterListToggled};
use ui_kit_gpui::glyph;
use ui_kit_gpui::theme::{self, palette, text};
use ui_kit_gpui::widgets::{icon_button, labelled, tip};

use super::folder_names::folder_name;
use super::{Sidebar, SidebarEvent};

const WIDTH: f32 = 288.0;
const ADD: usize = 0;
const ALL: usize = 1;
const FIXED: usize = 2;
pub(super) const ADD_FOLDER: &str = "Add folder…";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderChoice {
    pub path: PathBuf,
    pub name: SharedString,
    pub is_chosen: bool,
}

pub(super) type Anchor = Rc<Cell<Option<Bounds<Pixels>>>>;

pub(super) struct FilterPopup {
    list: Entity<FilterList>,
    opener: Option<FocusHandle>,
    _events: [Subscription; 2],
}

fn items(folders: &[FolderChoice]) -> Vec<FilterItem> {
    let is_filtered = folders.iter().any(|folder| folder.is_chosen);
    let mut items = vec![
        FilterItem::new(ADD_FOLDER)
            .glyph(glyph::FOLDER_PLUS)
            .search(""),
        FilterItem::new("All folders")
            .glyph(glyph::FOLDER)
            .checked(!is_filtered)
            .search(""),
    ];
    items.extend(folders.iter().map(|folder| {
        FilterItem::new(folder.name.clone())
            .glyph(glyph::FOLDER)
            .checked(folder.is_chosen)
            .search(folder.path.display().to_string())
    }));
    items
}

impl Sidebar {
    fn chosen_folders(&self) -> Vec<PathBuf> {
        let chosen = self.folders.iter().filter(|folder| folder.is_chosen);
        chosen.map(|folder| folder.path.clone()).collect()
    }

    pub fn name_of_folder(&self, folder: &Path) -> SharedString {
        let known = self.folders.iter().find(|known| known.path == folder);
        known.map_or_else(|| folder_name(folder), |known| known.name.clone())
    }

    pub(super) fn is_filtered(&self) -> bool {
        self.folders.iter().any(|folder| folder.is_chosen)
    }

    pub(super) fn show_folders(&mut self, folders: Vec<FolderChoice>, cx: &mut Context<Self>) {
        if self.folders == folders {
            return;
        }
        self.folders = folders;
        if let Some(popup) = &self.filter {
            let items = items(&self.folders);
            popup.list.update(cx, |list, cx| list.set_items(items, cx));
        }
    }

    pub(super) fn filter_button(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let chosen = self.folders.iter().filter(|folder| folder.is_chosen);
        let names: Vec<&str> = chosen.map(|folder| folder.name.as_ref()).collect();
        let label = if names.is_empty() {
            "Filter by folder".to_string()
        } else {
            format!("Folders: {}", names.join(", "))
        };
        let color = self.is_filtered().then(|| palette().accent);
        let anchor = self.filter_anchor.clone();
        let place = canvas(
            move |bounds, _, _| anchor.set(Some(bounds)),
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();
        let button = icon_button(
            "sidebar-filter",
            glyph::FUNNEL_SIMPLE,
            color,
            self.is_listed,
        );
        labelled(button, label.clone())
            .relative()
            .child(place)
            .when(self.filter.is_none(), |b| b.tooltip(tip(label)))
            .when(self.is_listed, |b| {
                b.on_click(cx.listener(|sidebar, _, window, cx| sidebar.open_filter(window, cx)))
            })
    }

    fn open_filter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let items = items(&self.folders);
        let list = cx.new(|cx| {
            FilterList::new("Search folders", cx)
                .with_width(WIDTH)
                .with_toggles()
                .with_items(items, cx)
        });
        let events = [
            cx.subscribe_in(&list, window, |sidebar, _, event, window, cx| match event {
                FilterListEvent::Chosen(at) => sidebar.choose_filter(*at, window, cx),
                FilterListEvent::Dismissed => sidebar.close_filter(window, cx),
                FilterListEvent::Action(_) => {}
            }),
            cx.subscribe_in(
                &list,
                window,
                |sidebar, _, FilterListToggled(at): &FilterListToggled, window, cx| {
                    sidebar.toggle_filter(*at, window, cx);
                },
            ),
        ];
        let opener = window.focused(cx);
        list.update(cx, |list, cx| {
            list.select_next(cx);
            list.focus(window, cx);
        });
        self.filter = Some(FilterPopup {
            list,
            opener,
            _events: events,
        });
        cx.notify();
    }

    fn close_filter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(popup) = self.filter.take() else {
            return;
        };
        match popup.opener.filter(|opener| opener.is_rendered(window)) {
            Some(opener) => window.focus(&opener, cx),
            None => cx.emit(SidebarEvent::LeaveSearch),
        }
        cx.notify();
    }

    fn choose_filter(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.close_filter(window, cx);
        cx.emit(match at {
            ADD => SidebarEvent::AddFolder,
            ALL => SidebarEvent::ShowFolders(Vec::new()),
            _ => {
                let chosen = self.folders.get(at - FIXED);
                SidebarEvent::ShowFolders(chosen.map(|f| f.path.clone()).into_iter().collect())
            }
        });
    }

    fn toggle_filter(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(toggled) = at.checked_sub(FIXED).and_then(|at| self.folders.get(at)) else {
            return self.choose_filter(at, window, cx);
        };
        let mut chosen = self.chosen_folders();
        if toggled.is_chosen {
            chosen.retain(|path| *path != toggled.path);
        } else {
            chosen.push(toggled.path.clone());
        }
        cx.emit(SidebarEvent::ShowFolders(chosen));
    }

    pub fn filter_layer(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let popup = self.filter.as_ref()?;
        let viewport = window.viewport_size();
        let near = self.filter_anchor.get();
        let list = popup.list.clone();
        let layer = popover_layer("sidebar-filter-layer", near, 1.0, list, window, cx);
        let whole = div()
            .relative()
            .w(viewport.width)
            .h(viewport.height)
            .font_family(theme::fonts(cx).body.clone())
            .text_size(px(text::BODY))
            .line_height(px(text::LINE_BODY))
            .text_color(palette().text)
            .child(layer);
        let origin = point(px(0.0), px(0.0));
        Some(deferred(anchored().position(origin).child(whole)).into_any_element())
    }
}
