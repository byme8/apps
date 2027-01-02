use std::collections::BTreeMap;

use super::entities::{
    Pick, PickedValue, StoredApp, StoredBriefing, StoredGroup, StoredLevel, StoredMode,
    StoredNotesSeen, StoredPlacedBy, StoredSendMode, StoredStanding, StoredTask, StoredThread,
};
use crate::harness::level::Level;
use crate::server::event::OptionValue;
use crate::store::conversation::{StoredSender, clipped};
use crate::store::record::{GroupId, GroupRecord, NotesSeen, Record, Saved};
use crate::store::standing::{Apparatus, Briefing, PlacedBy, Placing, Task};
use crate::thread::ThreadId;
use crate::thread::message::{SendMode, Sender};
use crate::thread::opening::Picked;
use crate::thread::unsent::Unsent;

const LONGEST_TITLE: usize = 64 * 1024;
const LONGEST_NAME: usize = 4 * 1024;

pub fn stored_app(saved: &Saved) -> StoredApp {
    let mut kept = saved.threads.iter().filter(|record| record.kept());
    let open = kept.find(|record| Some(record.id) == saved.open);
    let send_modes = saved.send_mode.iter();
    let default_modes = saved.default_modes.iter();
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
        open: open.map(|record| record.id.0),
        side_panel_width: saved.side_panel_width,
        must_shrink: false,
        hides_details: saved.hides_details,
        folders: saved.folders.clone(),
        folder_filter: saved.folder_filter.clone(),
        symbol_folders: saved.symbol_folders.clone(),
        apparatus: saved.apparatus.into(),
        boards: (&saved.boards).into(),
        is_returned: saved.apparatus.is_returned,
        default_modes: default_modes
            .map(|(harness, mode)| StoredMode {
                harness: harness.clone(),
                mode: mode.clone(),
            })
            .collect(),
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
    let default_modes = app.default_modes.into_iter();
    Saved {
        last_harness: app.last_harness,
        send_mode: send_mode.collect(),
        default_modes: default_modes
            .map(|stored| (stored.harness, stored.mode))
            .collect(),
        sidebar_width: app.sidebar_width,
        side_panel_width: app.side_panel_width,
        hides_details: app.hides_details,
        folders: app.folders,
        folder_filter: app.folder_filter,
        collapsed_folders: app.collapsed_folders,
        symbol_folders: app.symbol_folders,
        apparatus: Apparatus {
            is_returned: app.is_returned,
            ..app.apparatus.into()
        },
        boards: app.boards.into(),
        open: app.open.map(ThreadId),
        ..Saved::starting_at(app.next)
    }
}

pub fn stored_group(group: &GroupRecord, place: u32) -> StoredGroup {
    let by = group.notes_by.as_ref();
    StoredGroup {
        name: clipped(&group.name, LONGEST_NAME),
        collapsed: group.collapsed,
        place,
        notes: group.notes.clone(),
        revision: group.revision,
        notes_by: by.map(|by| StoredSender {
            thread: by.thread.0,
            title: clipped(&by.title, LONGEST_NAME),
        }),
    }
}

pub fn group(id: u64, stored: StoredGroup) -> GroupRecord {
    GroupRecord {
        id: GroupId(id),
        name: stored.name,
        collapsed: stored.collapsed,
        notes: stored.notes,
        revision: stored.revision,
        notes_by: stored.notes_by.map(Sender::from),
    }
}

fn stored_picks(picks: &BTreeMap<String, Picked>) -> Vec<Pick> {
    let of_each = picks.iter().flat_map(|(harness, picked)| {
        picked.iter().map(|(option, value)| Pick {
            harness: harness.clone(),
            option: option.clone(),
            value: match value {
                OptionValue::Choice(choice) => PickedValue::Choice(choice.clone()),
                OptionValue::Switch(is_on) => PickedValue::Switch(*is_on),
            },
        })
    });
    of_each.collect()
}

fn picks(stored: Vec<Pick>) -> BTreeMap<String, Picked> {
    let mut picks: BTreeMap<String, Picked> = BTreeMap::new();
    for pick in stored {
        let value = match pick.value {
            PickedValue::Choice(choice) => OptionValue::Choice(choice),
            PickedValue::Switch(is_on) => OptionValue::Switch(is_on),
        };
        let of_harness = picks.entry(pick.harness).or_default();
        of_harness.insert(pick.option, value);
    }
    picks
}

pub fn arranged(record: &Record, before: StoredThread) -> StoredThread {
    let title = record.title.as_ref();
    StoredThread {
        harness: record.harness.clone(),
        folder: record.folder.clone(),
        title: title.map(|title| clipped(title, LONGEST_TITLE)),
        group: record.group.map(|group| group.0),
        picks: stored_picks(&record.picks),
        unsent: before.unsent,
        started: record.started,
        settled: record.settled,
        unseen: record.unseen,
        created: record.created,
        used: record.used,
        last: before.last,
        removed: before.removed,
        left_files: before.left_files,
        parent: record.parent.map(|parent| parent.0),
        creator: record.creator.clone().map(StoredSender::from),
        folded: record.folded,
        aside: record.aside,
        halted: record.halted,
        has_given_title: record.has_given_title,
        notes_seen: record.notes_seen.map(|seen| StoredNotesSeen {
            group: seen.group.0,
            revision: seen.revision,
        }),
        mode_due: record.mode_due.map(StoredLevel::from),
        standing: StoredStanding::from(record.standing),
        line: record.line.clone(),
        since: record.since,
        progress: record.placing.progress.clone(),
        is_risky: record.placing.is_risky,
        placed_by: record.placing.placed_by.map(StoredPlacedBy::from),
        is_cut_off: record.placing.is_cut_off,
        has_talked: record.has_talked,
        task: record.task.clone().map(StoredTask::from),
        briefing: StoredBriefing::of(&record.briefing),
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
        picks: picks(stored.picks),
        unsent,
        harness: stored.harness,
        folder: stored.folder,
        parent: stored.parent.map(ThreadId),
        creator: stored.creator.map(Sender::from),
        folded: stored.folded,
        aside: stored.aside,
        halted: stored.halted,
        has_given_title: stored.has_given_title,
        notes_seen: stored.notes_seen.map(|seen| NotesSeen {
            group: GroupId(seen.group),
            revision: seen.revision,
        }),
        mode_due: stored.mode_due.map(Level::from),
        standing: stored.standing.into(),
        line: stored.line,
        since: stored.since,
        placing: Placing {
            progress: stored.progress,
            is_risky: stored.is_risky,
            placed_by: stored.placed_by.map(PlacedBy::from),
            is_cut_off: stored.is_cut_off,
        },
        has_talked: stored.has_talked,
        task: stored.task.map(Task::from),
        briefing: stored
            .briefing
            .map(Briefing::from)
            .unwrap_or_default()
            .into(),
        is_main: false,
    }
}

impl From<Level> for StoredLevel {
    fn from(level: Level) -> Self {
        match level {
            Level::Plan => Self::Plan,
            Level::Asks => Self::Asks,
            Level::Edits => Self::Edits,
            Level::Reviewed => Self::Reviewed,
            Level::Free => Self::Free,
        }
    }
}

impl From<StoredLevel> for Level {
    fn from(stored: StoredLevel) -> Self {
        match stored {
            StoredLevel::Plan => Self::Plan,
            StoredLevel::Asks => Self::Asks,
            StoredLevel::Edits => Self::Edits,
            StoredLevel::Reviewed => Self::Reviewed,
            StoredLevel::Free => Self::Free,
        }
    }
}
