use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Deserialize;

use crate::server::event::{AgentCommand, ConfigOption, Update};
use crate::store::Store;
use crate::store::conversation::Save;
use crate::store::record::{GroupId, GroupRecord, Record, Saved, TabRecord};
use crate::thread::ThreadId;
use crate::thread::message::{ImageFile, Message, MessageId, Outgoing, SendMode};
use crate::thread::opening::offer::Offer;
use crate::thread::session::SessionState;
use crate::thread::topics::{Got, Range, Told, TopicsChange};
use crate::thread::transcript::{Delivery, Speaker, Transcript};
use crate::thread::unsent::Unsent;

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
    groups: Vec<SeedGroup>,
    #[serde(default)]
    threads: Vec<SeedThread>,
    #[serde(default)]
    tabs: Vec<SeedTab>,
    active_tab: Option<u64>,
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
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SeedTab {
    thread: u64,
    #[serde(default)]
    pinned: bool,
    #[serde(default)]
    preview: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SeedThread {
    id: u64,
    harness: String,
    folder: PathBuf,
    used: u64,
    title: Option<String>,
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
#[serde(untagged)]
enum SeedEntry {
    Said {
        said: String,
        uuid: String,
        #[serde(default)]
        images: Vec<ImageFile>,
    },
    Context {
        context: String,
        #[serde(default)]
        parts: Vec<SeedPart>,
    },
    Break {
        r#break: String,
    },
    Heard(Update),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SeedPart {
    title: String,
    ranges: Vec<(u64, u64)>,
    got: Got,
    #[serde(default)]
    text: String,
}

impl From<SeedPart> for Told {
    fn from(part: SeedPart) -> Self {
        let ranges = part.ranges.into_iter();
        Self {
            title: part.title,
            ranges: ranges.map(|(from, to)| Range { from, to }).collect(),
            got: part.got,
            text: part.text,
        }
    }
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
            SeedEntry::Said { said, uuid, images } => {
                let message = Message { text: said, images };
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
        };
        let record = Record {
            title: self.title,
            started: self.started,
            settled: self.settled,
            unseen: self.unseen,
            group: self.group.map(GroupId),
            unsent: self.unsent,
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
    });
    let tabs = seed.tabs.into_iter().map(|tab| TabRecord {
        thread: ThreadId(tab.thread),
        pinned: tab.pinned,
        preview: tab.preview,
    });
    let mut store = Store::open(data.to_path_buf(), None);
    assert!(store.wait_for_list(LONGEST), "a database that opens");
    store.put(Saved {
        last_harness: seed.last_harness,
        send_mode: seed.send_mode,
        groups: groups.collect(),
        threads,
        tabs: tabs.collect(),
        active_tab: seed.active_tab.map(ThreadId),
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
