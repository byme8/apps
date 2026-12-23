use std::collections::{BTreeMap, HashSet};

use super::entities::{
    Pick, PickedValue, StoredApp, StoredGroup, StoredSendMode, StoredTab, StoredThread,
};
use crate::server::event::OptionValue;
use crate::store::conversation::clipped;
use crate::store::record::{GroupId, GroupRecord, Record, Saved, TabRecord};
use crate::thread::ThreadId;
use crate::thread::message::SendMode;
use crate::thread::unsent::Unsent;

const LONGEST_TITLE: usize = 64 * 1024;
const LONGEST_NAME: usize = 4 * 1024;

pub fn stored_app(saved: &Saved) -> StoredApp {
    let kept = saved.threads.iter().filter(|record| record.kept());
    let kept: HashSet<ThreadId> = kept.map(|record| record.id).collect();
    let tabs = saved.tabs.iter().filter(|tab| kept.contains(&tab.thread));
    let active = saved.active_tab.filter(|thread| kept.contains(thread));
    let send_modes = saved.send_mode.iter();
    StoredApp {
        next: saved.next,
        last_harness: saved.last_harness.clone(),
        send_modes: send_modes
            .map(|(harness, mode)| StoredSendMode {
                harness: harness.clone(),
                steers: *mode == SendMode::Steer,
            })
            .collect(),
        sidebar_width: saved.sidebar_width,
        collapsed_folders: saved.collapsed_folders.clone(),
        tabs: tabs
            .map(|tab| StoredTab {
                thread: tab.thread.0,
                pinned: tab.pinned,
                preview: tab.preview,
            })
            .collect(),
        active_tab: active.map(|thread| thread.0),
        must_shrink: false,
    }
}

pub fn saved(app: StoredApp) -> Saved {
    let send_mode = app.send_modes.into_iter().map(|stored| {
        let mode = if stored.steers {
            SendMode::Steer
        } else {
            SendMode::Queue
        };
        (stored.harness, mode)
    });
    let tabs = app.tabs.into_iter().map(|tab| TabRecord {
        thread: ThreadId(tab.thread),
        pinned: tab.pinned,
        preview: tab.preview,
    });
    Saved {
        last_harness: app.last_harness,
        send_mode: send_mode.collect(),
        sidebar_width: app.sidebar_width,
        collapsed_folders: app.collapsed_folders,
        tabs: tabs.collect(),
        active_tab: app.active_tab.map(ThreadId),
        ..Saved::starting_at(app.next)
    }
}

pub fn stored_group(group: &GroupRecord, place: u32) -> StoredGroup {
    StoredGroup {
        name: clipped(&group.name, LONGEST_NAME),
        collapsed: group.collapsed,
        place,
    }
}

pub fn group(id: u64, stored: StoredGroup) -> GroupRecord {
    GroupRecord {
        id: GroupId(id),
        name: stored.name,
        collapsed: stored.collapsed,
    }
}

fn picks(record: &Record, before: Vec<Pick>) -> Vec<Pick> {
    let own = record.options.iter().map(|(option, value)| Pick {
        harness: record.harness.clone(),
        option: option.clone(),
        value: match value {
            OptionValue::Choice(choice) => PickedValue::Choice(choice.clone()),
            OptionValue::Switch(is_on) => PickedValue::Switch(*is_on),
        },
    });
    let others = before.into_iter();
    let others = others.filter(|pick| pick.harness != record.harness);
    others.chain(own).collect()
}

fn options(picks: Vec<Pick>, harness: &str) -> BTreeMap<String, OptionValue> {
    let own = picks.into_iter().filter(|pick| pick.harness == harness);
    let options = own.map(|pick| {
        let value = match pick.value {
            PickedValue::Choice(choice) => OptionValue::Choice(choice),
            PickedValue::Switch(is_on) => OptionValue::Switch(is_on),
        };
        (pick.option, value)
    });
    options.collect()
}

pub fn arranged(record: &Record, before: StoredThread) -> StoredThread {
    let title = record.title.as_ref();
    StoredThread {
        harness: record.harness.clone(),
        folder: record.folder.clone(),
        title: title.map(|title| clipped(title, LONGEST_TITLE)),
        group: record.group.map(|group| group.0),
        picks: picks(record, before.picks),
        unsent: before.unsent,
        started: record.started,
        settled: record.settled,
        unseen: record.unseen,
        created: record.created,
        used: record.used,
        last: before.last,
        removed: before.removed,
        left_files: before.left_files,
    }
}

pub fn record(id: u64, stored: StoredThread, unsent: Unsent, session: Option<String>) -> Record {
    Record {
        id: ThreadId(id),
        session,
        title: stored.title,
        started: stored.started || stored.last > 0,
        settled: stored.settled,
        unseen: stored.unseen,
        group: stored.group.map(GroupId),
        created: stored.created,
        used: stored.used,
        options: options(stored.picks, &stored.harness),
        unsent,
        harness: stored.harness,
        folder: stored.folder,
    }
}
