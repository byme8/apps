use std::path::Path;

use rust_database::{Database, Entity, Layout};
use serde::{Deserialize, Serialize};

use super::super::support::{Scratch, open};
use super::last::list;
use super::{AGENT, FOLDER, no_older};
use crate::store::conversation::{FILE, Open, read_offer};
use crate::store::list::entities::GROUP;
use crate::thread::ThreadId;

#[derive(Entity, Serialize, Deserialize)]
#[entity(
    name = "offers",
    version = 2,
    upgrade = no_older,
    unique(of_folder = (harness, folder)),
    descending(newest = (harness, at))
)]
struct OfferOfVersion2 {
    harness: String,
    folder: String,
    at: u64,
    options: Vec<OptionOfVersion2>,
    commands: Vec<CommandOfVersion2>,
}

#[derive(Layout, Serialize, Deserialize)]
struct OptionOfVersion2 {
    id: String,
    name: String,
    description: Option<String>,
    groups: Vec<GroupOfVersion2>,
}

#[derive(Layout, Serialize, Deserialize)]
struct GroupOfVersion2 {
    name: Option<String>,
    values: Vec<ValueOfVersion2>,
}

#[derive(Layout, Serialize, Deserialize)]
struct ValueOfVersion2 {
    value: String,
    name: String,
    description: Option<String>,
    efforts: Option<Vec<String>>,
}

#[derive(Layout, Serialize, Deserialize)]
struct CommandOfVersion2 {
    name: String,
    description: String,
    hint: Option<String>,
}

fn offer() -> OfferOfVersion2 {
    let large = ValueOfVersion2 {
        value: "large".to_string(),
        name: "Large".to_string(),
        description: Some("Thinks longer".to_string()),
        efforts: Some(vec!["low".to_string(), "high".to_string()]),
    };
    OfferOfVersion2 {
        harness: AGENT.to_string(),
        folder: FOLDER.to_string(),
        at: 5,
        options: vec![OptionOfVersion2 {
            id: "model".to_string(),
            name: "Model".to_string(),
            description: Some("Who answers".to_string()),
            groups: vec![GroupOfVersion2 {
                name: Some("Current".to_string()),
                values: vec![large],
            }],
        }],
        commands: vec![CommandOfVersion2 {
            name: "review".to_string(),
            description: "Reviews".to_string(),
            hint: Some("a file".to_string()),
        }],
    }
}

fn published(folder: &Path) {
    let database = Database::builder()
        .collection::<list::Thread>()
        .collection::<OfferOfVersion2>()
        .open_or_migrate(folder.join(FILE), |_| {})
        .expect("a database from before levels");
    database
        .transaction(|tx| {
            let mut threads = tx.collection::<list::Thread>()?;
            threads.insert(3, GROUP, &list::thread("Release", None))?;
            threads.insert(4, GROUP, &list::thread("Exporter", Some(3)))?;
            tx.collection::<OfferOfVersion2>()?
                .insert(1, GROUP, &offer())
        })
        .expect("its records");
}

#[test]
fn threads_and_offers_from_before_levels_open_with_every_field() {
    // TEST_POINT: a thread kept before levels has no mode due, and a model of then lacks no mode
    let scratch = Scratch::new();
    published(scratch.path());

    let database = Open::at(scratch.path()).expect("the database");
    let view = database.view().expect("a view");
    let kept = read_offer(&view, AGENT, FOLDER).expect("a reading");
    let kept = kept.expect("the offer");
    drop((view, database));

    assert_eq!((kept.harness.as_str(), kept.at), (AGENT, 5));
    let [model] = &kept.offer.options[..] else {
        panic!("{} options", kept.offer.options.len());
    };
    assert_eq!((model.id.as_str(), model.name.as_str()), ("model", "Model"));
    assert_eq!(model.description.as_deref(), Some("Who answers"));
    assert_eq!(model.groups[0].name.as_deref(), Some("Current"));
    let [large] = &model.groups[0].values[..] else {
        panic!("{} models", model.groups[0].values.len());
    };
    assert_eq!(
        (large.value.as_str(), large.name.as_str()),
        ("large", "Large")
    );
    assert_eq!(large.description.as_deref(), Some("Thinks longer"));
    let efforts = large.efforts.as_ref().expect("its efforts");
    assert_eq!(efforts, &["low", "high"]);
    assert!(large.lacks.is_empty());
    let [command] = &kept.offer.commands[..] else {
        panic!("{} commands", kept.offer.commands.len());
    };
    assert_eq!(
        (command.name.as_str(), command.description.as_str()),
        ("review", "Reviews")
    );
    assert_eq!(command.hint.as_deref(), Some("a file"));

    let store = open(&scratch);
    assert_eq!(store.notices(), Vec::<String>::new());
    let thread = store.thread(ThreadId(4)).expect("the thread");
    assert_eq!(thread.mode_due, None);
    assert_eq!(
        (thread.harness.as_str(), &*thread.folder),
        (AGENT, Path::new(FOLDER))
    );
    assert_eq!(thread.title.as_deref(), Some("Exporter"));
    assert_eq!((thread.created, thread.used), (11, 12));
    assert_eq!(thread.parent, Some(ThreadId(3)));
    assert_eq!(thread.picks.len(), 1);
    assert!(thread.creator.is_some() && thread.notes_seen.is_some());
    assert!(thread.started && thread.unseen && !thread.settled && !thread.aside);
    assert!(thread.folded && thread.halted && thread.has_given_title);
    assert_eq!(thread.unsent.text, "half a thought");
    assert_eq!(
        (thread.unsent.images.len(), thread.unsent.queue.len()),
        (1, 1)
    );
}
