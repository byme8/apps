use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::check::check;
use super::merge::merge;
use super::{Range, Topic, Topics};

const POSITIONS: [u64; 4] = [1, 2, 3, 4];

fn described(number: u32, text: &str) -> Value {
    json!({
        "number": number,
        "title": format!("Topic {number}"),
        "mention": "About it.",
        "isFinished": false,
        "buildsOn": [],
        "text": text,
    })
}

fn answer(segments: &[(u64, u32)], topics: &[Value]) -> Value {
    let segments: Vec<Value> = segments
        .iter()
        .map(|(from, topic)| json!({ "from": from, "topic": topic }))
        .collect();
    json!({ "segments": segments, "topics": topics })
}

#[test]
fn an_answer_in_a_wrong_form_is_refused() {
    // TEST_POINT: stage 07 step 2, no entry may fall out of every topic and no position be invented
    let one = [described(1, "text")];
    let two = [described(1, "text"), described(2, "text")];
    let refused = [
        json!("not an object"),
        answer(&[(2, 1)], &one),
        answer(&[(1, 1), (9, 1)], &one),
        answer(&[(1, 1), (3, 1), (2, 1)], &one),
        answer(&[(1, 2)], &one),
        answer(&[(1, 1)], &two),
        answer(&[(1, 1)], &[described(1, "")]),
        answer(&[(1, 1)], &[described(1, "a"), described(1, "b")]),
    ];

    for wrong in refused {
        assert!(check(wrong.clone(), &POSITIONS, &[]).is_none(), "{wrong}");
    }
    assert!(check(answer(&[(1, 1)], &one), &POSITIONS, &[]).is_some());
}

#[test]
fn a_topic_that_comes_back_is_joined() {
    // TEST_POINT: R19, the return to an earlier matter is that topic, not a new one
    let segments = [(1, 1), (2, 2), (4, 1)];
    let topics = [described(1, "one"), described(2, "two")];
    let answer = check(answer(&segments, &topics), &POSITIONS, &[]).expect("an answer");
    let mut found: Vec<Topic> = Vec::new();

    merge(&mut found, &POSITIONS, answer);

    assert_eq!(found.len(), 2);
    let ranges = [Range { from: 1, to: 1 }, Range { from: 4, to: 4 }];
    assert_eq!(found[0].ranges, ranges);
    assert_eq!(found[1].ranges, [Range { from: 2, to: 3 }]);
}

#[test]
fn stored_topics_from_before_a_break_are_dropped() {
    // TEST_POINT: R20, what was cleared must not come back through a stored topic
    let segments = [(1, 1)];
    let answer = check(answer(&segments, &[described(1, "old")]), &POSITIONS, &[]);
    let mut found = Vec::new();
    merge(&mut found, &POSITIONS, answer.expect("an answer"));

    let kept = Topics::kept(found.clone(), BTreeMap::new(), 0);
    let cleared = Topics::kept(found, BTreeMap::new(), 3);

    assert_eq!(kept.list().len(), 1);
    assert!(cleared.list().is_empty());
    assert!(cleared.has_unsaved());
}
