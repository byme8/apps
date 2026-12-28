use std::sync::Arc;

use serde_json::json;

use super::{agent, changes, edit, step};
use crate::desk::Note;
use crate::desk::tests::support::saved;
use crate::desk::tests::{LONGEST_WAIT, MAIN, Room};
use crate::link::body::{Body, Part};
use crate::link::change::{Change, Outcome, Row};
use crate::link::intent::Intent;
use crate::link::scope::Scope;
use crate::store::tests::support::Scratch;

pub const RUN: &str = "sub-1";

pub fn working() -> Room {
    let mut room = Room::with(2, Some(1));
    room.starts_turn("go");
    room.hears(1, agent(RUN, "working"));
    room.hears(1, step(RUN, "asked", json!({ "text": "Look for it" })));
    room
}

impl Room {
    pub fn rows(&mut self, run: Option<&str>) -> Vec<Row> {
        self.desk.show();
        let talk = self.talk();
        let view = talk.view(run).expect("a view");
        let rows = view.entries.iter();
        rows.map(|entry| talk.row_in(run, entry, || None)).collect()
    }

    pub fn body(&mut self, run: Option<&str>, key: u64) -> Option<Arc<Body>> {
        self.desk.show();
        self.talk().view(run)?.bodies.get(&key).cloned()
    }

    fn compares(&mut self) -> Note {
        loop {
            let note = self.notes.recv_timeout(LONGEST_WAIT).expect("a note");
            if matches!(note, Note::Compared { .. }) {
                return note;
            }
            self.desk.take(note);
        }
    }

    fn compares_all(&mut self) {
        loop {
            self.desk.show();
            let Ok(note) = self
                .notes
                .recv_timeout(std::time::Duration::from_millis(300))
            else {
                return;
            };
            self.desk.take(note);
        }
    }
}

fn counted(row: &Row) -> Option<(u32, u32)> {
    match row {
        Row::Tool { counts, .. } => counts.as_ref().map(|counts| (counts.added, counts.removed)),
        _ => panic!("a tool"),
    }
}

fn has_patch(body: Option<Arc<Body>>) -> bool {
    let body = body.expect("a body");
    matches!(&body.parts[..], [Part::Diff { patch: Some(_), .. }])
}

#[test]
fn an_ended_sub_agent_can_be_opened_after_the_next_message_and_a_restart() {
    let mut room = working();
    let read = json!({
        "id": "tool-1", "title": "Read the exporter", "kind": "read", "status": "completed"
    });
    room.hears(1, step(RUN, "tool", read));
    room.hears(1, agent(RUN, "done"));
    room.hears(1, json!({ "event": "subAgents", "data": { "list": [] } }));

    let mut room = room.quits();
    let shown = &room.details().sub_agents[..];
    let [shown] = shown else {
        panic!("one sub-agent");
    };
    assert_eq!((shown.started, shown.ended), (1_000, Some(43_000)));
    assert_eq!(
        (shown.name.as_str(), shown.context),
        ("Find it", Some(16_902))
    );
    room.shows_run(Some(RUN));
    let rows = room.rows(Some(RUN));
    let [Row::Text { text, .. }, Row::Tool { title, outcome, .. }] = &rows[..] else {
        panic!("a task and a tool");
    };
    assert_eq!(text, "Look for it");
    assert_eq!(
        (title.as_str(), *outcome),
        ("Read the exporter", Outcome::Done)
    );
}

#[test]
fn a_window_gets_the_entries_of_a_sub_agent_live_and_then_the_thread_again() {
    let mut room = working();
    let batches = room.subscribes();
    changes(&batches);
    room.shows_run(Some(RUN));
    room.desk.show();
    let picture = |told: Vec<Change>| {
        let mut pictures = told.into_iter().filter_map(|change| match change {
            Change::Picture { scope, entries } => Some((scope?.sub_agent, entries.len())),
            _ => None,
        });
        pictures.next_back()
    };
    let shown = picture(changes(&batches));
    assert_eq!(shown, Some((Some(RUN.to_string()), 1)));

    let said = json!({ "messageId": "a", "text": "It is here." });
    room.hears(1, step(RUN, "text", said));
    room.desk.show();
    let told = changes(&batches);
    let new = told.iter().find_map(|change| match change {
        Change::Entry { entry } => Some(entry.key),
        _ => None,
    });
    assert_eq!(new, Some(2));

    room.shows_run(None);
    room.desk.show();
    assert_eq!(picture(changes(&batches)), Some((None, 1)));
}

#[test]
fn rows_folds_bodies_and_counts_of_a_sub_agent_are_its_own() {
    let mut room = working();
    let _batches = room.subscribes();
    room.hears(1, json!({ "event": "tool", "data": edit("own", "one\n") }));
    room.hears(1, step(RUN, "tool", edit("run", "one\ntwo\nthree\nfour\n")));
    room.shows_run(Some(RUN));
    room.compares_all();
    let (own, run) = (room.rows(None), room.rows(Some(RUN)));
    assert_eq!(counted(&own[1]), Some((0, 1)));
    assert_eq!(counted(&run[1]), Some((2, 0)));

    let (scope, entry) = (room.scope(), 2);
    room.intend(Intent::Unfold { scope, entry });
    room.compares_all();
    assert!(has_patch(room.body(Some(RUN), 2)));
    assert_eq!(room.body(None, 2), None);

    let scope = Scope {
        thread: 1,
        sub_agent: None,
    };
    let unfold = Intent::Unfold {
        scope: scope.clone(),
        entry,
    };
    room.intend(unfold);
    room.compares_all();
    assert!(has_patch(room.body(None, 2)));
    let own = room.body(None, 2);
    let fold = Intent::Fold {
        scope: room.scope(),
        entry,
    };
    room.intend(fold);
    assert_eq!(room.body(Some(RUN), 2), None);
    assert_eq!(room.body(None, 2), own);
}

#[test]
fn a_sub_agent_that_is_left_is_forgotten_and_what_comes_late_is_dropped() {
    let mut room = working();
    let _batches = room.subscribes();
    room.hears(1, step(RUN, "tool", edit("run", "one\n")));
    room.shows_run(Some(RUN));
    room.compares_all();
    let (scope, entry) = (room.scope(), 2);
    room.intend(Intent::Unfold {
        scope: scope.clone(),
        entry,
    });
    room.desk.show();
    let late = room.compares();
    room.intend(Intent::Show {
        scope: Scope {
            sub_agent: None,
            ..scope.clone()
        },
    });
    room.desk.show();
    room.desk.take(late);
    room.desk.intend(
        MAIN,
        Intent::Unfold {
            scope: scope.clone(),
            entry,
        },
    );
    assert!(room.talk().view(Some(RUN)).is_none());
    assert_eq!(room.body(None, 2), None);

    room.shows_run(Some(RUN));
    assert_eq!(room.body(Some(RUN), 2), None);
    room.compares_all();
    assert_eq!(counted(&room.rows(Some(RUN))[1]), Some((0, 1)));
}

#[test]
fn only_a_sub_agent_of_the_open_thread_is_shown_and_opening_any_thread_leaves_it() {
    let mut room = working();
    room.shows_run(Some("sub-9"));
    assert_eq!(room.scope().sub_agent, None);
    room.shows_run(Some(RUN));
    let shown = room.scope();
    assert_eq!(shown.sub_agent.as_deref(), Some(RUN));
    room.goes_to(1);
    assert_eq!(room.scope().sub_agent, None);

    room.goes_to(2);
    room.does(Intent::Show { scope: shown });
    let scope = room.scope();
    assert_eq!((scope.thread, scope.sub_agent), (2, None));
}

#[test]
fn a_window_whose_sub_agent_is_gone_shows_the_thread_again() {
    let scratch = Scratch::new();
    let start = saved(&scratch, 1, Some(1));
    let mut room = Room::keeping(scratch, start);
    let window = room.desk.window_mut(MAIN).expect("the window");
    if let Some(scope) = &mut window.open {
        scope.sub_agent = Some("gone".to_string());
    }
    room.desk.show();
    assert_eq!(room.scope().sub_agent, None);
}
