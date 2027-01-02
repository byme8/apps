use flume::Receiver;

use super::showing::kinds;
use super::support::flush_in;
use super::{MAIN, Room};
use crate::desk::{Note, WindowName};
use crate::link::beside::settings::SettingsAct;
use crate::link::change::Batch;
use crate::link::intent::Intent;

const SETTINGS: WindowName = WindowName::Settings;

impl Room {
    fn subscribes_in(&mut self, window: WindowName) -> Receiver<Batch> {
        let (changes, batches) = flume::unbounded();
        self.desk.take(Note::Subscribe {
            window,
            send: Box::new(move |batch| changes.send(batch).is_ok()),
        });
        self.desk.show();
        batches
    }

    fn opens_settings(&mut self) -> Receiver<Batch> {
        self.intend(Intent::OpenSettings);
        assert_eq!(self.hears_host(), ["open settings"]);
        self.subscribes_in(SETTINGS)
    }
}

#[test]
fn a_further_window_gets_only_what_is_its_own() {
    let mut room = Room::with(2, Some(1));
    let main = room.subscribes();
    main.try_iter().count();
    let settings = room.opens_settings();

    let first = settings.try_recv().expect("a batch");
    assert_eq!((first.number, first.whole), (1, true));
    assert_eq!(kinds(&first), ["appearance", "device", "settings"]);

    room.goes_to(2);
    room.desk.show();
    assert!(settings.try_recv().is_err());
    assert!(main.try_iter().count() > 0);
}

#[test]
fn a_window_that_is_not_open_is_not_heard() {
    let mut room = Room::new();
    let settings = room.subscribes_in(SETTINGS);
    assert!(settings.try_recv().is_err());
    assert_eq!(room.desk.windows.len(), 1);
}

#[test]
fn a_further_window_does_nothing_to_a_thread() {
    let mut room = Room::with(2, Some(1));
    let _settings = room.opens_settings();
    for intent in [
        Intent::Open { thread: 2 },
        Intent::Remove { thread: 1 },
        Intent::New { folder: None },
    ] {
        room.desk.intend(SETTINGS, intent);
    }
    room.desk.intend(
        SETTINGS,
        Intent::Settings {
            act: SettingsAct::CheckAgain,
        },
    );
    room.pump();
    assert_eq!(room.open(), Some(1));
    assert_eq!(room.dialog(), None);
}

#[test]
fn closing_or_losing_a_further_window_leaves_harness_and_the_thread() {
    let mut room = Room::with(1, Some(1));
    let _settings = room.opens_settings();
    room.note(Note::Crashed {
        window: SETTINGS,
        times: 3,
    });
    assert_eq!(room.open(), Some(1));

    room.desk.intend(SETTINGS, Intent::CloseWindow);
    room.note(Note::Closed { window: SETTINGS });
    assert_eq!(room.hears_host(), ["close settings"]);
    assert_eq!(room.desk.windows.len(), 1);
    assert!(room.desk.leaving.is_none());

    room.note(Note::Closed { window: MAIN });
    assert_eq!(room.desk.windows.len(), 1);
}

#[test]
fn the_main_window_that_is_closed_asks_to_quit() {
    let mut room = Room::with(1, Some(1));
    let batches = room.subscribes();
    room.intend(Intent::CloseWindow);
    let sent: Vec<Batch> = batches.try_iter().collect();
    assert!(flush_in(&sent).is_some());
}
