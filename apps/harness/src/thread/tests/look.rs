use std::sync::Arc;

use serde_json::json;

use super::carrying::{command, reply, said, sent};
use super::support::{ended, heard};
use crate::thread::Thread;
use crate::thread::context::look::{self, AT_ONCE, Search};

const LIMIT: usize = 30_000;
const MORE: &str = "There are more matches.";
const NOTHING: &str = "Nothing in this conversation has all of these words.";
const NO_ENTRY: &str = "There is no entry at or after this position.";

fn found(thread: &Thread, words: &str) -> String {
    let mut search = Search::new(words, thread.names().clone(), thread.asked_at());
    while search.go_on(thread.transcript(), AT_ONCE) {}
    search.answer()
}

fn read(thread: &Thread, position: u64, count: usize, from: usize) -> String {
    look::read(thread.transcript(), position, count, from, thread.names())
}

fn position_of(thread: &Thread, kind_of: &str) -> u64 {
    let answer = found(thread, kind_of);
    let inside = answer.split(['[', ']']).nth(1);
    inside.and_then(|at| at.parse().ok()).expect("a position")
}

fn whole_body(thread: &Thread, position: u64) -> String {
    let mut body = String::new();
    let mut from = 0;
    for _ in 0..10 {
        let answer = read(thread, position, 1, from);
        let (part, next) = match answer.rsplit_once("\n\nGo on with position ") {
            Some((part, next)) => (part, Some(next)),
            None => (answer.as_str(), None),
        };
        assert!(part.chars().count() <= LIMIT, "{}", part.chars().count());
        body.push_str(part.split_once('\n').expect("a head and a body").1);
        let Some(next) = next else {
            return body;
        };
        let (at, start) = next.split_once(", from ").expect("where to go on");
        assert_eq!(at, position.to_string());
        from = start.trim_end_matches('.').parse().expect("a number");
    }
    panic!("the entry has no end");
}

fn with_tool(line: &str, output: &str) -> Thread {
    let mut thread = super::carrying::talked(&[]);
    sent(&mut thread, "run it");
    heard(&mut thread, command("t1", line, output, "completed"));
    heard(&mut thread, ended("endTurn"));
    thread
}

#[test]
fn a_command_of_40000_characters_is_read_whole_in_parts() {
    // TEST_POINT: review fix, a huge title must not fill the answer and leave no way forward
    let line = format!("echo {}", "c".repeat(40_000));
    let thread = with_tool(&line, "printed");
    let position = position_of(&thread, "printed");

    let body = whole_body(&thread, position);

    assert_eq!(body, format!("$ {line}\nprinted"));
}

#[test]
fn an_output_longer_than_the_limit_is_read_whole_in_parts() {
    // TEST_POINT: stage 05 step 1, `from` goes on inside an entry longer than one answer
    let output: String = (0..12_000).map(|at| format!("{at},")).collect();
    let thread = with_tool("list", &output);
    let position = position_of(&thread, "list");

    let body = whole_body(&thread, position);

    assert_eq!(body, format!("$ list\n{output}"));
}

#[test]
fn a_command_shown_as_one_line_is_read_with_its_whole_output() {
    // TEST_POINT: stage 05, what the context leaves out can be looked up
    let thread = with_tool("ls", "first file\nsecond file");
    let position = position_of(&thread, "second");

    let answer = read(&thread, position, 1, 0);

    assert!(
        answer.ends_with("$ ls\nfirst file\nsecond file"),
        "{answer}"
    );
}

#[test]
fn a_tool_title_is_cut_at_200_characters_in_the_head() {
    // TEST_POINT: review fix, one command must not take the whole context or answer
    let line = "d".repeat(500);
    let thread = with_tool(&line, "printed");
    let position = position_of(&thread, "printed");

    let answer = read(&thread, position, 1, 0);

    let head = answer.lines().next().expect("a head");
    assert_eq!(head.matches('d').count(), 201, "{head}");
    assert!(head.ends_with("(done)"));
}

#[test]
fn a_search_needs_all_words_ignores_case_and_gives_excerpts() {
    // TEST_POINT: stage 05 step 1
    let long = format!("{} Apple and BANANA {}", "x".repeat(600), "y".repeat(600));
    let mut thread = super::carrying::talked(&[("apple only", "fine")]);
    said(&mut thread, "question", &long);

    let answer = found(&thread, "apple banana");

    assert!(answer.contains("Apple and BANANA"), "{answer}");
    assert!(answer.contains('\u{2026}') && answer.chars().count() < 400);
    assert!(!answer.contains("apple only"));
    assert_eq!(found(&thread, "apple cherry"), NOTHING);
}

#[test]
fn a_search_stops_at_its_limit_and_says_that_there_are_more() {
    // TEST_POINT: stage 05 step 1, the answer stays small and is not taken for complete
    let mut thread = super::carrying::talked(&[]);
    for at in 0..25 {
        said(&mut thread, &format!("needle {at}"), "ok");
    }

    let answer = found(&thread, "needle");

    assert_eq!(answer.matches("] User:").count(), 20);
    assert!(answer.contains("needle 24") && !answer.contains("needle 4\n"));
    assert!(answer.contains(MORE));
}

#[test]
fn a_look_up_reaches_nothing_from_before_a_clear() {
    // TEST_POINT: D15, the agent cannot search or read what the user cleared
    let mut thread = super::carrying::talked(&[("the hidden word", "old")]);
    sent(&mut thread, "/clear");
    heard(
        &mut thread,
        json!({ "event": "session", "data": { "session": "cleared" } }),
    );
    heard(&mut thread, ended("endTurn"));
    said(&mut thread, "after", "new");

    assert_eq!(found(&thread, "hidden"), NOTHING);
    assert_eq!(read(&thread, 1, 5, 0), NO_ENTRY);
}

#[test]
fn the_agents_own_look_ups_and_the_running_question_are_not_found() {
    // TEST_POINT: stage 05 step 6, a search must not find the question that asked for it
    let mut thread = super::carrying::talked(&[]);
    thread.know(Arc::default());
    sent(&mut thread, "where is the walrus?");
    heard(
        &mut thread,
        json!({ "event": "tool", "data": {
            "id": "l1",
            "title": "Search the conversation for walrus",
            "kind": "lookUp",
            "status": "completed",
            "content": [{ "kind": "text", "value": "walrus" }],
        }}),
    );

    assert_eq!(found(&thread, "walrus"), NOTHING);

    heard(&mut thread, reply("No walrus here."));
    heard(&mut thread, ended("endTurn"));
    assert!(found(&thread, "walrus").contains("No walrus here."));
}
