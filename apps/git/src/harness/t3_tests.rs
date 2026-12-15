use std::path::PathBuf;

use super::t3::{merge, parse};
use super::{HarnessThread, ThreadState};

const LISTED: &[u8] = br#"[
    {"threadId":"a","projectId":"p1","title":"Running","status":"running","updatedAt":"1970-01-01T00:01:00.000Z","settled":false,"parentThreadId":null,"extra":1},
    {"threadId":"b","projectId":"p1","title":"Asks","status":"waiting"},
    {"threadId":"c","projectId":"p1","title":"Done","status":"completed"},
    {"threadId":"d","projectId":"p1","title":"Settled","status":"completed","settled":true},
    {"threadId":"e","projectId":"p1","title":"Child","status":"running","parentThreadId":"a"}
]"#;

fn shape(threads: &[HarnessThread]) -> Vec<(&str, &str, ThreadState, Option<i64>)> {
    threads
        .iter()
        .map(|t| (t.id.as_str(), t.project.as_str(), t.state, t.updated))
        .collect()
}

#[test]
fn parse_keeps_open_top_level_threads_and_maps_their_state() {
    let parsed = parse(LISTED).unwrap();
    assert!(parsed.iter().all(|(project, _)| project == "p1"));
    let threads: Vec<_> = parsed.into_iter().map(|(_, t)| t).collect();
    assert_eq!(
        shape(&threads),
        vec![
            ("a", "", ThreadState::Running, Some(60)),
            ("b", "", ThreadState::Waiting, None),
            ("c", "", ThreadState::Idle, None),
        ]
    );
}

#[test]
fn parse_rejects_text_that_is_not_a_thread_list() {
    assert!(parse(b"No T3 Code project matches 'x'.").is_err());
}

#[test]
fn merge_names_a_project_by_its_shortest_folder_and_drops_repeats() {
    let listed = || parse(LISTED).unwrap();
    let found = vec![
        (PathBuf::from("D:/m/TheApp/Git"), listed()),
        (PathBuf::from("D:/m/TheApp"), listed()),
    ];
    let merged = merge(found);
    assert_eq!(merged.len(), 3);
    assert!(merged.iter().all(|t| t.project == "TheApp"));
}
