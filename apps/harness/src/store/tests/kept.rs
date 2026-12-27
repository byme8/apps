use std::path::{Path, PathBuf};
use std::time::Duration;

use gpui::TestAppContext;

use super::removal::holds;
use super::support::{Scratch, flush, open};
use crate::store::Store;
use crate::store::conversation::Save;
use crate::thread::ThreadId;
use crate::thread::message::{Message, MessageId, Outgoing};
use crate::thread::session::SessionState;
use crate::thread::sub_agents::{KeptRun, SubAgent, SubAgentState};
use crate::thread::topics::{Got, Range, Told, Topic, TopicsChange};
use crate::thread::transcript::kept::Kept;
use crate::thread::transcript::{Content, Delivery, Speaker, Text, Transcript};

const WORD: &str = "zithermarmalade";
const LONGEST: Duration = Duration::from_secs(20);

fn topics(note: u64) -> TopicsChange {
    let topic = Topic {
        number: 1,
        title: format!("Title {WORD}"),
        mention: format!("Mention {WORD}"),
        is_finished: true,
        builds_on: vec![2],
        text: format!("Text {WORD}"),
        ranges: vec![Range { from: 1, to: 2 }, Range { from: 5, to: 5 }],
    };
    let told = Told {
        title: topic.title.clone(),
        ranges: topic.ranges.clone(),
        got: Got::Mention,
        text: topic.mention.clone(),
    };
    TopicsChange {
        list: Some(vec![topic]),
        told: [(note, vec![told])].into(),
    }
}

fn session(id: &str, seen: u64) -> SessionState {
    SessionState {
        id: id.to_string(),
        mark: Some(format!("mark of {id}")),
        sent: vec!["sent-1".to_string()],
        seen,
    }
}

fn sub_agent() -> KeptRun {
    let text = |speaker, text: String| Content::Text(Text::new(speaker, None, text));
    KeptRun {
        about: SubAgent {
            id: "sub-1".to_string(),
            name: format!("Find {WORD}"),
            kind: Some("general-purpose".to_string()),
            state: SubAgentState::Failed,
            started: 1_000,
            ended: Some(43_000),
            context: Some(16_902),
            doing: None,
        },
        harness: "claude".to_string(),
        entries: vec![
            text(Speaker::User, format!("Look for {WORD}")),
            text(Speaker::Agent, format!("{WORD} ").repeat(100_000)),
        ],
    }
}

fn sessions() -> [(String, SessionState); 2] {
    [
        ("claude".to_string(), session("one", 2)),
        ("fake".to_string(), session("two", 4)),
    ]
}

fn saved_thread(store: &mut Store, cx: &mut TestAppContext) -> (ThreadId, u64) {
    let id = cx.update(|cx| {
        let id = store.new_thread(cx, "claude", Path::new("/work"));
        store.edit(cx, id, |record| record.started = true);
        id
    });
    let mut transcript = Transcript::default();
    let outgoing = Outgoing {
        id: MessageId(1),
        uuid: "uuid-1".to_string(),
        message: Message::plain("hello"),
        context: None,
    };
    transcript.say(&outgoing, Delivery::Delivered);
    transcript.remark(Speaker::Break, "cleared");
    let note = transcript.remark(Speaker::Context, format!("Sent the {WORD}"));
    store.conversations().save(Save {
        thread: id,
        harness: "claude".to_string(),
        folder: PathBuf::from("/work"),
        collected: transcript.collect(),
        sessions: sessions().into(),
        topics: topics(note),
        unsent: None,
        sub_agents: vec![sub_agent()],
    });
    flush(store);
    (id, note)
}

fn kept(store: &Store, id: ThreadId) -> Kept {
    let reading = store.conversations().read(id, "claude", Path::new("/work"));
    let read = reading.recv_timeout(LONGEST).expect("an answer");
    read.expect("a conversation")
}

#[gpui::test]
fn topics_sessions_sub_agents_a_break_and_a_context_note_come_back_unchanged(
    cx: &mut TestAppContext,
) {
    // TEST_POINT: R8 and R20, what agents know and what was told them survives a restart
    let scratch = Scratch::new();
    let mut store = open(&scratch);
    let (id, note) = saved_thread(&mut store, cx);
    drop(store);

    let again = open(&scratch);
    let kept = kept(&again, id);

    let written = topics(note);
    assert_eq!(Some(kept.topics), written.list);
    assert_eq!(kept.told, written.told);
    assert_eq!(kept.sessions, sessions().into());
    let [run] = &kept.sub_agents[..] else {
        panic!("{} sub-agents", kept.sub_agents.len());
    };
    assert_eq!(run.about, sub_agent().about);
    let shape = |run: &KeptRun| format!("{:?}", run.entries);
    assert!(shape(run) == shape(&sub_agent()), "other steps");
    let speakers: Vec<Speaker> = kept
        .entries
        .iter()
        .filter_map(|entry| match &entry.content {
            Content::Text(text) => Some(text.speaker),
            Content::Tool(_) | Content::Plan(_) => None,
        })
        .collect();
    assert_eq!(speakers, [Speaker::User, Speaker::Break, Speaker::Context]);
}

#[gpui::test]
fn added_folders_and_the_folder_filter_come_back(cx: &mut TestAppContext) {
    // TEST_POINT: the sidebar is as the user left it
    let scratch = Scratch::new();
    let mut store = open(&scratch);
    let folders = vec![PathBuf::from("/work/empty"), PathBuf::from("/work/b")];
    let filter = vec![PathBuf::from("/work/b")];
    cx.update(|cx| {
        store.change(cx, |saved| {
            saved.folders.clone_from(&folders);
            saved.folder_filter.clone_from(&filter);
        });
    });
    drop(store);

    let again = open(&scratch);

    assert_eq!(again.saved().folders, folders);
    assert_eq!(again.saved().folder_filter, filter);
}

#[gpui::test]
fn the_words_of_topics_sub_agents_and_context_notes_are_erased_with_the_thread(
    cx: &mut TestAppContext,
) {
    // TEST_POINT: R13 and R20, a summary of a removed conversation is the conversation too
    let scratch = Scratch::new();
    let mut store = open(&scratch);
    let (id, _) = saved_thread(&mut store, cx);
    assert!(holds(scratch.path(), WORD));

    cx.update(|cx| store.remove(cx, id));
    flush(&store);
    drop(store);
    let again = open(&scratch);
    flush(&again);
    drop(again);

    assert!(!holds(scratch.path(), WORD));
}
