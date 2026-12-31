use std::path::{Path, PathBuf};

use super::support::{Scratch, open};
use crate::server::event::OptionValue;
use crate::store::Store;
use crate::store::record::Saved;
use crate::thread::citation::{Citation, Side, Source};
use crate::thread::message::{ImageFile, Message, SendMode};
use crate::thread::unsent::Unsent;

fn rich_unsent() -> Unsent {
    let citation = Citation {
        quote: "let width = 3;".to_string(),
        comment: "Why three?".to_string(),
        source: Source::diff("src/list.rs", Side::New, 4, 6),
    };
    Unsent {
        text: "half a thought".to_string(),
        citations: vec![citation],
        images: vec![ImageFile("1-1.png".to_string())],
        queue: vec![Message::plain("queued"), Message::plain("steered")],
        ids: vec![None, Some("steered-id".to_string())],
    }
}

pub(super) fn filled(store: &mut Store) -> Saved {
    let first = store.new_thread("claude", Path::new("/work/a"));
    let second = store.new_thread("claude", Path::new("/work/b"));
    store.edit(first, |record| {
        record.started = true;
        record.title = Some("Fix the scroll".to_string());
        record
            .picked_mut()
            .insert("mode".to_string(), OptionValue::Choice("plan".into()));
        record
            .picked_mut()
            .insert("fast".to_string(), OptionValue::Switch(true));
        record.unsent = rich_unsent();
    });
    store.edit(second, |record| {
        record.unsent.text = "only a draft".to_string()
    });
    store.change(|saved| {
        let group = saved.add_group("Release".to_string());
        saved.move_thread(first, Some(group));
        saved
            .send_mode
            .insert("claude".to_string(), SendMode::Steer);
        saved.open = Some(second);
        saved.sidebar_width = Some(312.0);
        saved.side_panel_width = Some(520);
        saved.collapsed_folders.push(PathBuf::from("/work/b"));
        saved.symbol_folders.push(PathBuf::from("/work"));
    });
    store.saved().clone()
}

#[test]
fn save_and_load_give_the_same_threads_groups_unsent_text_citations_and_queue() {
    // TEST_POINT: R11, whatever was typed or arranged before quitting is there after the restart
    let scratch = Scratch::new();
    let mut store = open(&scratch);
    assert!(store.notices().is_empty());
    let before = filled(&mut store);
    drop(store);

    let again = open(&scratch);

    assert!(again.notices().is_empty());
    assert_eq!(again.saved(), &before);
    let record = &again.saved().threads[0];
    assert_eq!(record.unsent.citations[0].comment, "Why three?");
    assert_eq!(record.unsent.queue.len(), 2);
    assert_eq!(record.unsent.ids, [None, Some("steered-id".to_string())]);
}

#[test]
fn an_empty_draft_is_not_written_and_ids_are_not_used_twice() {
    // TEST_POINT: a draft with nothing in it leaves no trace, and its number is not reused
    let scratch = Scratch::new();
    let mut store = open(&scratch);
    let draft = store.new_thread("claude", Path::new("/work"));
    drop(store);

    let again = open(&scratch);

    assert!(again.saved().threads.is_empty());
    assert!(again.saved().next > draft.0);
}
