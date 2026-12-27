mod entries;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Deserialize;

use crate::server::event::{AgentCommand, ConfigOption};
use crate::store::Store;
use crate::store::conversation::Save;
use crate::store::record::{GroupId, GroupRecord, NotesSeen, Record, Saved};
use crate::thread::ThreadId;
use crate::thread::message::{Message, MessageId, Outgoing, SendMode, Sender};
use crate::thread::opening::Picked;
use crate::thread::opening::offer::Offer;
use crate::thread::session::SessionState;
use crate::thread::topics::{Told, TopicsChange};
use crate::thread::transcript::{Delivery, Speaker, Transcript};
use crate::thread::unsent::Unsent;
use entries::SeedEntry;

const FILE: &str = "seed.json";
const LONGEST: Duration = Duration::from_secs(20);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Seed {
    next: u64,
    last_harness: Option<String>,
    #[serde(default)]
    send_mode: BTreeMap<String, SendMode>,
    #[serde(default)]
    default_modes: BTreeMap<String, String>,
    sidebar_width: Option<f32>,
    #[serde(default)]
    groups: Vec<SeedGroup>,
    #[serde(default)]
    threads: Vec<SeedThread>,
    open: Option<u64>,
    #[serde(default)]
    offers: Vec<SeedOffer>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SeedGroup {
    id: u64,
    name: String,
    #[serde(default)]
    collapsed: bool,
    #[serde(default)]
    notes: String,
    #[serde(default)]
    revision: u64,
    by: Option<Sender>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SeedThread {
    id: u64,
    harness: String,
    folder: PathBuf,
    used: u64,
    title: Option<String>,
    #[serde(default)]
    has_given_title: bool,
    group: Option<u64>,
    session: Option<SeedSession>,
    #[serde(default)]
    started: bool,
    #[serde(default)]
    settled: bool,
    #[serde(default)]
    unseen: bool,
    #[serde(default)]
    unsent: Unsent,
    parent: Option<u64>,
    creator: Option<Sender>,
    #[serde(default)]
    halted: bool,
    #[serde(default)]
    folded: bool,
    #[serde(default)]
    aside: bool,
    notes_seen: Option<(u64, u64)>,
    #[serde(default)]
    picks: BTreeMap<String, Picked>,
    #[serde(default)]
    entries: Vec<SeedEntry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SeedSession {
    id: String,
    mark: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SeedOffer {
    harness: String,
    folder: PathBuf,
    options: Vec<ConfigOption>,
    commands: Vec<AgentCommand>,
}

fn transcript(harness: &str, entries: Vec<SeedEntry>) -> (Transcript, TopicsChange) {
    let mut transcript = Transcript::default();
    transcript.speak_for(&harness.into());
    let mut topics = TopicsChange::default();
    for (id, entry) in (0..).zip(entries) {
        match entry {
            SeedEntry::Said {
                said: text,
                uuid,
                images,
                from,
            } => {
                let message = Message { text, images, from };
                let outgoing = Outgoing {
                    id: MessageId(id),
                    uuid,
                    message,
                    context: None,
                };
                transcript.say(&outgoing, Delivery::Delivered);
            }
            SeedEntry::Context { context, parts } => {
                let note = transcript.remark(Speaker::Context, context);
                let told = parts.into_iter().map(Told::from);
                topics.told.insert(note, told.collect());
            }
            SeedEntry::Notes { notes } => {
                transcript.remark(Speaker::Notes, notes);
            }
            SeedEntry::Break { r#break } => {
                transcript.remark(Speaker::Break, r#break);
            }
            SeedEntry::Heard(update) => {
                let unshown = transcript.take(update);
                assert!(unshown.is_none(), "an entry that no conversation shows");
            }
        }
    }
    (transcript, topics)
}

impl SeedThread {
    fn split(self) -> (Record, Save) {
        let id = ThreadId(self.id);
        let (mut transcript, topics) = transcript(&self.harness, self.entries);
        let session = self.session.map(|session| {
            let state = SessionState {
                id: session.id,
                mark: Some(session.mark),
                sent: Vec::new(),
                seen: transcript.last(),
            };
            (self.harness.clone(), state)
        });
        let save = Save {
            thread: id,
            harness: self.harness.clone(),
            folder: self.folder.clone(),
            collected: transcript.collect(),
            sessions: session.into_iter().collect(),
            topics,
            unsent: None,
            sub_agents: Vec::new(),
        };
        let record = Record {
            title: self.title,
            has_given_title: self.has_given_title,
            started: self.started,
            settled: self.settled,
            unseen: self.unseen,
            group: self.group.map(GroupId),
            unsent: self.unsent,
            parent: self.parent.map(ThreadId),
            creator: self.creator,
            halted: self.halted,
            folded: self.folded,
            aside: self.aside,
            notes_seen: self.notes_seen.map(|(group, revision)| NotesSeen {
                group: GroupId(group),
                revision,
            }),
            picks: self.picks,
            ..Record::new(id, &self.harness, &self.folder, self.used)
        };
        (record, save)
    }
}

pub fn plant(data: &Path) {
    let Ok(text) = fs::read_to_string(data.join(FILE)) else {
        return;
    };
    let seed: Seed = serde_json::from_str(&text).expect("a seed in its own shape");
    let (threads, saves): (Vec<_>, Vec<_>) =
        seed.threads.into_iter().map(SeedThread::split).unzip();
    let groups = seed.groups.into_iter().map(|group| GroupRecord {
        id: GroupId(group.id),
        name: group.name,
        collapsed: group.collapsed,
        notes: group.notes,
        revision: group.revision,
        notes_by: group.by,
    });
    let mut store = Store::open(data.to_path_buf(), None);
    assert!(store.wait_for_list(LONGEST), "a database that opens");
    store.put(Saved {
        last_harness: seed.last_harness,
        send_mode: seed.send_mode,
        default_modes: seed.default_modes,
        sidebar_width: seed.sidebar_width,
        groups: groups.collect(),
        threads,
        open: seed.open.map(ThreadId),
        ..Saved::starting_at(seed.next)
    });
    let conversations = store.conversations();
    for save in saves {
        conversations.save(save);
    }
    for offered in seed.offers {
        let offer = Offer {
            options: offered.options,
            commands: offered.commands,
        };
        conversations.keep_offer(&offered.harness, &offered.folder, offer);
    }
    assert!(store.end(), "a seed that is not written");
    assert_eq!(store.failure(), None);
}
