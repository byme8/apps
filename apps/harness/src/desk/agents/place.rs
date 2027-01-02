use super::{joined, quoted};
use crate::server::harness_call::WishedPlace;
use crate::store::record::{GroupId, Saved};
use crate::store::tree::Place;
use crate::thread::ThreadId;

pub fn no_group(saved: &Saved, name: &str, so: &str) -> String {
    let start = format!("There is no group {}, {so}.", quoted(name));
    if saved.groups.is_empty() {
        return format!("{start} There are no groups yet; create_group makes one.");
    }
    let names: Vec<String> = saved.groups.iter().map(|g| quoted(&g.name)).collect();
    format!("{start} The groups are: {}.", joined(&names))
}

pub fn is_main(thread: ThreadId, so: &str) -> String {
    format!("Thread {} is the main thread of Apparatus, {so}.", thread.0)
}

fn under(saved: &Saved, parent: ThreadId, so: &str) -> Result<Place, String> {
    let number = parent.0;
    let mut threads = saved.threads.iter();
    match threads.find(|record| record.id == parent) {
        None => Err(format!(
            "There is no thread {number}, {so}. list_threads shows all of them."
        )),
        Some(record) if !record.started => {
            Err(format!("Thread {number} has not been started yet, {so}."))
        }
        Some(record) if record.is_main => Err(is_main(parent, so)),
        Some(_) => Ok(Place::Under(parent)),
    }
}

pub fn agreed(saved: &Saved, wished: &WishedPlace, so: &str) -> Result<Place, String> {
    let group = wished.group.as_deref();
    let group = group.map(str::trim).filter(|name| !name.is_empty());
    match (wished.under, group, wished.top) {
        (Some(parent), None, false) => under(saved, parent, so),
        (None, Some(name), false) => match saved.group_named(name) {
            Some(group) => Ok(Place::Group(group.id)),
            None => Err(no_group(saved, name, so)),
        },
        (None, None, true) => Ok(Place::Folder),
        _ => Err(format!(
            "Give exactly one place: under, group or top, {so}."
        )),
    }
}

pub fn group_name(saved: &Saved, group: GroupId) -> String {
    let name = saved.group(group).map(|group| quoted(&group.name));
    name.unwrap_or_default()
}

pub fn shown(saved: &Saved, place: Place, creator: ThreadId) -> String {
    let is_settled = |id: ThreadId| {
        let mut settled = saved.threads.iter().filter(|record| record.is_settled());
        settled.any(|record| record.id == id)
    };
    match place {
        Place::Under(parent) if parent == creator => "under this thread".to_string(),
        Place::Under(parent) if is_settled(parent) => {
            format!("under thread {}, which is settled", parent.0)
        }
        Place::Under(parent) => format!("under thread {}", parent.0),
        Place::Group(group) => format!("in the group {}", group_name(saved, group)),
        Place::Folder => "on the top level of its folder".to_string(),
    }
}
