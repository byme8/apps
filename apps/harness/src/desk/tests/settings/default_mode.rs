use super::super::Room;
use super::super::support::saved;
use super::{agent, ready};
use crate::link::beside::settings::SettingsAct;
use crate::link::intent::Intent;
use crate::server::event::OptionValue;
use crate::store::tests::support::Scratch;
use crate::thread::ThreadId;
use crate::thread::options::MODE;

const DRAFT: u64 = 1;
const OWN_CHOICE: u64 = 2;
const STARTED: u64 = 3;

fn choice(mode: &str) -> OptionValue {
    OptionValue::Choice(mode.to_string())
}

impl Room {
    fn defaults_to(&mut self, mode: Option<&str>) {
        self.sets(SettingsAct::DefaultMode {
            harness: "fake".to_string(),
            mode: mode.map(str::to_string),
        });
    }

    fn mode_of(&self, thread: u64) -> Option<OptionValue> {
        let record = self.record(thread).expect("a thread");
        record.picked().get(MODE).cloned()
    }
}

fn with_drafts() -> Room {
    let scratch = Scratch::new();
    let mut list = saved(&scratch, 3, Some(DRAFT));
    for record in &mut list.threads {
        record.started = record.id.0 == STARTED;
        record.has_given_title = true;
        if record.id.0 == OWN_CHOICE {
            record.picked_mut().insert(MODE.to_string(), choice("ask"));
        }
    }
    let mut room = Room::keeping(scratch, list);
    room.offers(&[agent("fake", &ready())]);
    for thread in [DRAFT, STARTED] {
        let session = Some("kept".to_string());
        room.desk
            .store
            .edit(ThreadId(thread), |record| record.session = session);
    }
    room
}

#[test]
fn a_new_default_reaches_only_a_draft_that_still_has_the_old_one() {
    let mut room = with_drafts();
    room.defaults_to(Some("plan"));
    assert_eq!(room.mode_of(DRAFT), Some(choice("plan")));
    assert_eq!(room.mode_of(OWN_CHOICE), Some(choice("ask")));
    assert_eq!(room.mode_of(STARTED), None);
    let session = |room: &Room, thread| room.record(thread).and_then(|r| r.session.clone());
    assert_eq!(session(&room, DRAFT), None);
    assert!(session(&room, STARTED).is_some());

    let row = &room.settings().modes[0];
    assert_eq!(
        (row.value.as_str(), row.about.as_str()),
        ("Plan", "Only reads.")
    );

    room.defaults_to(None);
    assert_eq!(room.mode_of(DRAFT), None);
    assert_eq!(room.mode_of(OWN_CHOICE), Some(choice("ask")));
    assert_eq!(room.settings().modes[0].value, "Set by Fake agent");
}

#[test]
fn a_new_thread_starts_in_the_default_also_after_a_restart() {
    let mut room = with_drafts();
    room.defaults_to(Some("plan"));
    let mut room = room.restart();
    room.offers(&[agent("fake", &ready())]);
    assert_eq!(room.settings().modes[0].chosen.as_deref(), Some("plan"));

    let folder = room.record(DRAFT).expect("a thread").folder.clone();
    let folder = Some(folder.display().to_string());
    room.does(Intent::New { folder });
    assert!(room.thread() > STARTED);
    assert_eq!(room.mode_of(room.thread()), Some(choice("plan")));
}
