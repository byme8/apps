mod app_v4;
mod app_v5;
mod app_v6;
mod thread_v2;
mod thread_v3;

use rust_database::{Layout, Result, decode_previous};
use serde::{Deserialize, Serialize};

use super::entities::{StoredApp, StoredGroup, StoredStanding, StoredThread};

#[derive(Layout, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct StoredTab {
    pub thread: u64,
    pub pinned: bool,
    pub preview: bool,
}

fn in_front(tabs: &[StoredTab], active: Option<u64>) -> Option<u64> {
    let active = tabs.iter().find(|tab| Some(tab.thread) == active);
    let pinned = || tabs.iter().find(|tab| tab.pinned);
    let front = active.or_else(pinned).or(tabs.first());
    front.map(|tab| tab.thread)
}

mod v1 {
    use std::path::PathBuf;

    use rust_database::Entity;
    use serde::{Deserialize, Serialize};

    use super::StoredTab;
    use crate::store::list::entities::{Pick, StoredSendMode, StoredUnsent};

    #[derive(Entity, Serialize, Deserialize)]
    #[entity(name = "app")]
    pub struct StoredApp {
        pub next: u64,
        pub last_harness: Option<String>,
        pub send_modes: Vec<StoredSendMode>,
        pub sidebar_width: Option<f32>,
        pub collapsed_folders: Vec<PathBuf>,
        pub tabs: Vec<StoredTab>,
        pub active_tab: Option<u64>,
        pub must_shrink: bool,
    }

    #[derive(Entity, Serialize, Deserialize)]
    #[entity(name = "groups")]
    pub struct StoredGroup {
        pub name: String,
        pub collapsed: bool,
        pub place: u32,
    }

    #[derive(Entity, Serialize, Deserialize)]
    #[entity(name = "threads")]
    pub struct StoredThread {
        pub harness: String,
        pub folder: PathBuf,
        pub title: Option<String>,
        pub group: Option<u64>,
        pub picks: Vec<Pick>,
        pub unsent: StoredUnsent,
        pub started: bool,
        pub settled: bool,
        pub unseen: bool,
        pub created: u64,
        pub used: u64,
        pub last: u64,
        pub removed: bool,
        pub left_files: Vec<String>,
    }
}

mod v2 {
    use std::path::PathBuf;

    use rust_database::Entity;
    use serde::{Deserialize, Serialize};

    use super::StoredTab;
    use crate::store::list::entities::StoredSendMode;

    #[derive(Entity, Serialize, Deserialize)]
    #[entity(name = "app")]
    pub struct StoredApp {
        pub next: u64,
        pub last_harness: Option<String>,
        pub send_modes: Vec<StoredSendMode>,
        pub sidebar_width: Option<f32>,
        pub collapsed_folders: Vec<PathBuf>,
        pub tabs: Vec<StoredTab>,
        pub active_tab: Option<u64>,
        pub must_shrink: bool,
        pub hides_details: bool,
    }
}

mod v3 {
    use std::path::PathBuf;

    use rust_database::Entity;
    use serde::{Deserialize, Serialize};

    use super::StoredTab;
    use crate::store::list::entities::StoredSendMode;

    #[derive(Entity, Serialize, Deserialize)]
    #[entity(name = "app")]
    pub struct StoredApp {
        pub next: u64,
        pub last_harness: Option<String>,
        pub send_modes: Vec<StoredSendMode>,
        pub sidebar_width: Option<f32>,
        pub collapsed_folders: Vec<PathBuf>,
        pub tabs: Vec<StoredTab>,
        pub active_tab: Option<u64>,
        pub must_shrink: bool,
        pub hides_details: bool,
        pub folders: Vec<PathBuf>,
        pub folder_filter: Vec<PathBuf>,
    }
}

pub fn upgrade_app(version: u32, body: &[u8]) -> Result<StoredApp> {
    match version {
        1 => {
            let old: v1::StoredApp = decode_previous(body)?;
            Ok(StoredApp {
                next: old.next,
                last_harness: old.last_harness,
                send_modes: old.send_modes,
                sidebar_width: old.sidebar_width,
                collapsed_folders: old.collapsed_folders,
                open: in_front(&old.tabs, old.active_tab),
                must_shrink: old.must_shrink,
                ..StoredApp::default()
            })
        }
        2 => {
            let old: v2::StoredApp = decode_previous(body)?;
            Ok(StoredApp {
                next: old.next,
                last_harness: old.last_harness,
                send_modes: old.send_modes,
                sidebar_width: old.sidebar_width,
                collapsed_folders: old.collapsed_folders,
                open: in_front(&old.tabs, old.active_tab),
                must_shrink: old.must_shrink,
                hides_details: old.hides_details,
                ..StoredApp::default()
            })
        }
        3 => {
            let old: v3::StoredApp = decode_previous(body)?;
            Ok(StoredApp {
                next: old.next,
                last_harness: old.last_harness,
                send_modes: old.send_modes,
                sidebar_width: old.sidebar_width,
                collapsed_folders: old.collapsed_folders,
                open: in_front(&old.tabs, old.active_tab),
                must_shrink: old.must_shrink,
                hides_details: old.hides_details,
                folders: old.folders,
                folder_filter: old.folder_filter,
                ..StoredApp::default()
            })
        }
        4 => Ok(decode_previous::<app_v4::StoredApp>(body)?.into()),
        5 => Ok(decode_previous::<app_v5::StoredApp>(body)?.into()),
        6 => Ok(decode_previous::<app_v6::StoredApp>(body)?.into()),
        other => Err(format!("the app record has the unknown version {other}").into()),
    }
}

pub fn upgrade_group(version: u32, body: &[u8]) -> Result<StoredGroup> {
    if version != 1 {
        return Err(format!("a group has the unknown version {version}").into());
    }
    let old: v1::StoredGroup = decode_previous(body)?;
    Ok(StoredGroup {
        name: old.name,
        collapsed: old.collapsed,
        place: old.place,
        notes: String::new(),
        revision: 0,
        notes_by: None,
    })
}

pub fn upgrade_thread(version: u32, body: &[u8]) -> Result<StoredThread> {
    if version == 2 {
        return Ok(decode_previous::<thread_v2::StoredThread>(body)?.into());
    }
    if version == 3 {
        return Ok(decode_previous::<thread_v3::StoredThread>(body)?.into());
    }
    if version != 1 {
        return Err(format!("a thread has the unknown version {version}").into());
    }
    let old: v1::StoredThread = decode_previous(body)?;
    Ok(StoredThread {
        harness: old.harness,
        folder: old.folder,
        title: old.title,
        group: old.group,
        picks: old.picks,
        unsent: old.unsent,
        started: old.started,
        settled: old.settled,
        unseen: old.unseen,
        created: old.created,
        used: old.used,
        last: old.last,
        removed: old.removed,
        left_files: old.left_files,
        parent: None,
        creator: None,
        folded: false,
        aside: false,
        halted: false,
        has_given_title: false,
        notes_seen: None,
        mode_due: None,
        standing: StoredStanding::Reply,
        line: String::new(),
        since: old.used,
    })
}
