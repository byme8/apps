use std::path::Path;

use serde_json::json;

use super::{agent, changes};
use crate::desk::tests::Room;
use crate::desk::tests::support::saved;
use crate::link::around::details::{Details, NotesOf, StartedBy, Usage};
use crate::link::change::Change;
use crate::link::intent::Intent;
use crate::store::record::{GroupId, GroupRecord};
use crate::store::tests::support::Scratch;
use crate::thread::ThreadId;
use crate::thread::message::Sender;

fn cards(told: Vec<Change>) -> Vec<Details> {
    let cards = told.into_iter().filter_map(|change| match change {
        Change::Details { details, .. } => details,
        _ => None,
    });
    cards.collect()
}

#[test]
fn the_details_card_has_the_context_the_agent_reports() {
    let mut room = Room::with(1, Some(1));
    room.starts_turn("go");
    assert_eq!(room.details().usage, None);
    let usage = json!({ "event": "usage", "data": { "used": 24_000, "size": 200_000, "compactsAt": 167_000 } });
    room.hears(1, usage);
    let usage = Usage {
        used: 24_000,
        size: 200_000,
        compacts_at: Some(167_000),
    };
    assert_eq!(room.details().usage, Some(usage));
}

#[test]
fn the_card_tells_the_folder_the_creator_the_notes_and_that_the_thread_is_settled() {
    let scratch = Scratch::new();
    let project = scratch.file("project");
    let mut start = saved(&scratch, 2, Some(1));
    start.threads[0].creator = Some(Sender {
        thread: ThreadId(2),
        title: "As it was called".to_string(),
    });
    start.threads[0].group = Some(GroupId(1));
    start.threads[1].title = Some("Release".to_string());
    start.groups.push(GroupRecord {
        id: GroupId(1),
        name: "Web".to_string(),
        notes: "Short lines.".to_string(),
        collapsed: false,
        revision: 1,
        notes_by: None,
    });
    let mut room = Room::keeping(scratch, start);
    let card = room.details();
    assert_eq!(card.path, project.display().to_string());
    let started_by = StartedBy {
        thread: Some(2),
        title: "Release".to_string(),
    };
    assert_eq!(card.started_by, Some(started_by));
    let notes = NotesOf {
        group: 1,
        name: "Web".to_string(),
        has_notes: true,
    };
    assert_eq!(card.notes, Some(notes));

    room.does(Intent::OpenFolder { thread: 1 });
    let opened = format!("open_folder {}", project.display());
    assert!(room.hears_host().contains(&opened));

    room.desk.remove(&[ThreadId(2)]);
    let gone = StartedBy {
        thread: None,
        title: "As it was called".to_string(),
    };
    assert_eq!(room.details().started_by, Some(gone));
}

#[test]
fn a_settled_thread_says_so_on_its_card() {
    let scratch = Scratch::new();
    let mut start = saved(&scratch, 1, Some(1));
    assert!(!start.threads[0].is_settled());
    start.threads[0].aside = true;
    let mut room = Room::keeping(scratch, start);
    assert!(room.details().is_settled);
}

#[test]
fn whether_the_card_is_hidden_is_kept() {
    let mut room = Room::with(1, Some(1));
    assert!(!room.around().is_hidden);
    room.does(Intent::KeepDetails { is_shown: false });
    assert!(room.around().is_hidden);
    let mut room = room.quits();
    assert!(room.around().is_hidden);
    room.does(Intent::KeepDetails { is_shown: true });
    assert!(!room.around().is_hidden);
}

#[test]
fn the_width_of_the_side_panel_is_kept() {
    let mut room = Room::with(1, Some(1));
    assert_eq!(room.around().side_panel_width, None);
    room.does(Intent::SidePanelWidth { width: 520 });
    assert_eq!(room.around().side_panel_width, Some(520));
    let mut room = room.quits();
    assert_eq!(room.around().side_panel_width, Some(520));
}

#[test]
fn steps_that_follow_each_other_send_one_card_and_the_last_state_still_comes() {
    let mut room = Room::with(1, Some(1));
    room.starts_turn("go");
    let batches = room.subscribes();
    let first = changes(&batches);
    assert_eq!(cards(first).len(), 1);
    for used in 1..=20 {
        let data = json!({ "used": used, "size": 100 });
        room.hears(1, json!({ "event": "usage", "data": data }));
        room.desk.show();
    }
    let sent = cards(changes(&batches));
    assert!(sent.len() <= 2, "{} cards", sent.len());
    let last = room.details().usage.map(|usage| usage.used);
    assert_eq!(last, Some(20));
}

#[test]
fn another_thread_has_its_card_at_once() {
    let mut room = Room::with(2, Some(1));
    room.starts_turn("go");
    room.hears(1, agent("sub-1", "working"));
    room.details();
    room.goes_to(2);
    assert_eq!(room.details().sub_agents, []);
    room.goes_to(1);
    assert_eq!(room.details().sub_agents.len(), 1);
}

#[test]
fn working_sub_agents_come_first_and_then_the_one_that_ended_last() {
    let mut room = Room::with(1, Some(1));
    room.starts_turn("go");
    let list = json!([
        { "id": "a", "name": "a", "state": "done", "started": 1, "ended": 5 },
        { "id": "b", "name": "b", "state": "working", "started": 4 },
        { "id": "c", "name": "c", "state": "failed", "started": 2, "ended": 9 },
        { "id": "d", "name": "d", "state": "working", "started": 3 },
    ]);
    room.hears(1, json!({ "event": "subAgents", "data": { "list": list } }));
    let shown = room.details().sub_agents;
    let shown: Vec<&str> = shown.iter().map(|agent| agent.id.as_str()).collect();
    assert_eq!(shown, ["d", "b", "c", "a"]);
}

#[test]
fn a_folder_inside_the_home_folder_is_shown_from_there() {
    let home = Path::new("/home/me");
    let shown = |folder: &str| crate::desk::around::home_shortened(Path::new(folder), Some(home));
    assert_eq!(shown("/home/me"), "~");
    assert_eq!(shown("/home/me/work"), "~/work");
    assert_eq!(shown("/home/other"), "/home/other");
}
