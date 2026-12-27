use gpui::{Context, WeakEntity};
use ui_kit_gpui::menu::MenuItem;

use super::super::drafts::of_draft;
use super::super::model::{GroupName, Row};
use super::super::name_dialog::Naming;
use super::super::state_slot::STILL_ACTIVE;
use super::super::{Sidebar, SidebarEvent};
use super::{asking, sending};
use crate::store::record::GroupId;
use crate::store::tree::Place;
use crate::thread::ThreadId;

const NO_PARENT: &str = "There is no thread it can go under.";

pub struct Stands {
    group: Option<GroupId>,
    is_below: bool,
    pub asks: bool,
    asks_to_settle: bool,
    has_parents: bool,
}

pub fn rename(id: ThreadId, sidebar: &WeakEntity<Sidebar>) -> MenuItem {
    asking("Rename…", sidebar, Naming::Thread(id))
}

fn copy_session(row: &Row, sidebar: &WeakEntity<Sidebar>) -> MenuItem {
    let id = row.id;
    sending("Copy session id", row.has_session, sidebar, move || {
        SidebarEvent::CopySession(id)
    })
}

fn remove(id: ThreadId, asks: bool, sidebar: &WeakEntity<Sidebar>) -> MenuItem {
    let label = if asks { "Remove…" } else { "Remove" };
    sending(label, true, sidebar, move || SidebarEvent::Remove(id)).destructive()
}

pub fn move_to(
    id: ThreadId,
    stands: &Stands,
    groups: &[GroupName],
    sidebar: &WeakEntity<Sidebar>,
) -> MenuItem {
    let on_top_of = stands.group.filter(|_| !stands.is_below);
    let mut places: Vec<MenuItem> = groups
        .iter()
        .map(|group| {
            let (sidebar, target) = (sidebar.clone(), group.id);
            MenuItem::action(group.name.clone(), true, move |_, cx| {
                let event = SidebarEvent::MoveTo(id, Place::Group(target));
                let _ = sidebar.update(cx, |sidebar, cx| sidebar.send(event, cx));
            })
            .checked(on_top_of == Some(target))
        })
        .collect();
    if !places.is_empty() {
        places.push(MenuItem::separator());
    }
    places.push(asking("New group…", sidebar, Naming::New(Some(id))));
    if stands.group.is_some() {
        places.push(sending("Folder group", true, sidebar, move || {
            SidebarEvent::MoveTo(id, Place::Folder)
        }));
    }
    if stands.is_below {
        let top = stands.group.map_or(Place::Folder, Place::Group);
        places.push(sending("Top level", true, sidebar, move || {
            SidebarEvent::MoveTo(id, top)
        }));
    }
    MenuItem::submenu("Move to", true, places)
}

pub fn move_under(id: ThreadId, stands: &Stands, sidebar: &WeakEntity<Sidebar>) -> MenuItem {
    let under = sending("Move under…", stands.has_parents, sidebar, move || {
        SidebarEvent::AskParent(id)
    });
    if stands.has_parents {
        under
    } else {
        under.tooltip(NO_PARENT)
    }
}

fn settle(row: &Row, stands: &Stands, sidebar: &WeakEntity<Sidebar>) -> MenuItem {
    let id = row.id;
    let label = if stands.asks_to_settle {
        "Settle…"
    } else {
        "Settle"
    };
    let is_active = row.mark.is_active();
    let settle = sending(label, !is_active, sidebar, move || SidebarEvent::Settle(id));
    if is_active {
        settle.tooltip(STILL_ACTIVE)
    } else {
        settle
    }
}

fn of_thread(
    row: &Row,
    stands: &Stands,
    groups: &[GroupName],
    sidebar: &WeakEntity<Sidebar>,
) -> Vec<MenuItem> {
    let id = row.id;
    let folded = row.is_folded();
    let fold = (row.below > 0).then(|| {
        let does = if folded { "Unfold" } else { "Fold" };
        sending(does, true, sidebar, move || SidebarEvent::Fold(id, !folded))
    });
    let others = [
        sending("New thread under this one", true, sidebar, move || {
            SidebarEvent::NewThreadUnder(id)
        }),
        rename(id, sidebar),
        move_to(id, stands, groups, sidebar),
        move_under(id, stands, sidebar),
        settle(row, stands, sidebar),
        copy_session(row, sidebar),
        remove(id, stands.asks, sidebar),
    ];
    fold.into_iter().chain(others).collect()
}

fn of_settled(row: &Row, sidebar: &WeakEntity<Sidebar>) -> Vec<MenuItem> {
    let id = row.id;
    vec![
        sending("Bring back", true, sidebar, move || {
            SidebarEvent::BringBack(id)
        }),
        rename(id, sidebar),
        copy_session(row, sidebar),
        remove(id, row.asks_before_removal(), sidebar),
    ]
}

impl Sidebar {
    fn stands(&self, id: ThreadId) -> Option<Stands> {
        let row = self.listed_row(id)?;
        Some(Stands {
            group: self.listed_group(id),
            is_below: row.level > 0,
            asks: row.asks_before_removal(),
            asks_to_settle: self.has_settleable_below(id),
            has_parents: !self.parents_for(id).is_empty(),
        })
    }

    pub(super) fn items_for(&self, row: &Row, cx: &mut Context<Self>) -> Vec<MenuItem> {
        let sidebar = cx.weak_entity();
        let mut settled = self.settled.iter().flat_map(|section| &section.rows);
        if settled.any(|settled| settled.id == row.id) {
            return of_settled(row, &sidebar);
        }
        let Some(stands) = self.stands(row.id) else {
            return Vec::new();
        };
        let of_row = if row.is_draft { of_draft } else { of_thread };
        of_row(row, &stands, &self.groups, &sidebar)
    }

    pub fn thread_items(&self, id: ThreadId, cx: &mut Context<Self>) -> Vec<MenuItem> {
        let row = self.known_row(id);
        row.map_or_else(Vec::new, |row| self.items_for(row, cx))
    }
}
