use std::path::{Path, PathBuf};

use gpui::{Context, DismissEvent, Pixels, Point, WeakEntity, Window, prelude::*};
use ui_kit_gpui::menu::{ContextMenu, MenuItem};

use super::model::{GroupName, Row, SectionKey};
use super::name_dialog::Naming;
use super::{Sidebar, SidebarEvent, Spot};
use crate::store::record::GroupId;
use crate::thread::ThreadId;

fn sending(
    label: &'static str,
    enabled: bool,
    sidebar: &WeakEntity<Sidebar>,
    event: impl Fn() -> SidebarEvent + 'static,
) -> MenuItem {
    let sidebar = sidebar.clone();
    MenuItem::action(label, enabled, move |_, cx| {
        let _ = sidebar.update(cx, |sidebar, cx| sidebar.send(event(), cx));
    })
}

fn asking(label: &'static str, sidebar: &WeakEntity<Sidebar>, naming: Naming) -> MenuItem {
    let sidebar = sidebar.clone();
    MenuItem::action(label, true, move |window, cx| {
        let _ = sidebar.update(cx, |sidebar, cx| sidebar.ask_name(naming, window, cx));
    })
}

fn move_to(
    id: ThreadId,
    present: Option<GroupId>,
    groups: &[GroupName],
    sidebar: &WeakEntity<Sidebar>,
) -> MenuItem {
    let mut places: Vec<MenuItem> = groups
        .iter()
        .map(|group| {
            let (sidebar, target) = (sidebar.clone(), group.id);
            MenuItem::action(group.name.clone(), true, move |_, cx| {
                let event = SidebarEvent::MoveTo(id, Some(target));
                let _ = sidebar.update(cx, |sidebar, cx| sidebar.send(event, cx));
            })
            .checked(present == Some(target))
        })
        .collect();
    if !places.is_empty() {
        places.push(MenuItem::separator());
    }
    places.push(asking("New group…", sidebar, Naming::New(id)));
    if present.is_some() {
        places.push(sending("Folder group", true, sidebar, move || {
            SidebarEvent::MoveTo(id, None)
        }));
    }
    MenuItem::submenu("Move to", true, places)
}

fn of_thread(
    row: &Row,
    present: Option<GroupId>,
    groups: &[GroupName],
    sidebar: &WeakEntity<Sidebar>,
) -> Vec<MenuItem> {
    let id = row.id;
    let remove = if row.asks_before_removal() {
        "Remove…"
    } else {
        "Remove"
    };
    vec![
        move_to(id, present, groups, sidebar),
        sending("Copy session id", row.has_session, sidebar, move || {
            SidebarEvent::CopySession(id)
        }),
        sending(remove, true, sidebar, move || SidebarEvent::Remove(id)).destructive(),
    ]
}

fn of_group(id: GroupId, groups: &[GroupName], sidebar: &WeakEntity<Sidebar>) -> Vec<MenuItem> {
    let is_first = groups.first().is_some_and(|group| group.id == id);
    let is_last = groups.last().is_some_and(|group| group.id == id);
    vec![
        asking("Rename…", sidebar, Naming::Rename(id)),
        sending("Move up", !is_first, sidebar, move || {
            SidebarEvent::MoveGroup(id, -1)
        }),
        sending("Move down", !is_last, sidebar, move || {
            SidebarEvent::MoveGroup(id, 1)
        }),
        sending("Delete", true, sidebar, move || SidebarEvent::Delete(id)).destructive(),
    ]
}

fn of_folder(
    folder: &Path,
    is_empty: bool,
    is_filtered: bool,
    sidebar: &WeakEntity<Sidebar>,
) -> Vec<MenuItem> {
    let with = |event: fn(PathBuf) -> SidebarEvent| {
        let folder = folder.to_path_buf();
        move || event(folder.clone())
    };
    let filter = if is_filtered {
        sending("Show all folders", true, sidebar, || {
            SidebarEvent::ShowFolders(Vec::new())
        })
    } else {
        let only = with(|folder| SidebarEvent::ShowFolders(vec![folder]));
        sending("Show only this folder", true, sidebar, only)
    };
    vec![
        sending("New thread", true, sidebar, with(SidebarEvent::NewThreadIn)),
        filter,
        sending(
            "Remove from sidebar",
            is_empty,
            sidebar,
            with(SidebarEvent::RemoveFolder),
        ),
    ]
}

impl Sidebar {
    pub(super) fn send(&mut self, event: SidebarEvent, cx: &mut Context<Self>) {
        self.follows_cursor = matches!(
            event,
            SidebarEvent::MoveTo(..) | SidebarEvent::MoveToNew(..) | SidebarEvent::MoveGroup(..)
        );
        cx.emit(event);
    }

    fn group_of(&self, id: ThreadId) -> Option<GroupId> {
        let mut sections = self.sections.iter();
        let section = sections.find(|section| section.rows.iter().any(|row| row.id == id))?;
        match section.key {
            SectionKey::Group(group) => Some(group),
            SectionKey::Folder(_) => None,
        }
    }

    pub(super) fn open_menu(
        &mut self,
        spot: Spot,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let sidebar = cx.weak_entity();
        let items = match &spot {
            Spot::Thread(id) => {
                let Some(row) = self.row(*id) else {
                    return;
                };
                of_thread(row, self.group_of(*id), &self.groups, &sidebar)
            }
            Spot::Header(SectionKey::Group(id)) => of_group(*id, &self.groups, &sidebar),
            Spot::Header(SectionKey::Folder(folder)) => {
                let mut listed = self.listed.iter();
                let section =
                    listed.find(|section| section.key == SectionKey::Folder(folder.clone()));
                let is_empty = section.is_some_and(|section| section.rows.is_empty());
                of_folder(folder, is_empty, self.is_filtered(), &sidebar)
            }
        };
        self.move_cursor(spot, cx);
        let menu = cx.new(|cx| ContextMenu::new(at, items, window, cx));
        let closed = cx.subscribe(&menu, |sidebar, _, _: &DismissEvent, cx| {
            sidebar.menu = None;
            cx.notify();
        });
        self.menu = Some((menu, closed));
        cx.notify();
    }
}
