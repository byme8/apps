use super::{keys, listed, path, thread, two_folders};
use crate::harness::{Harness, HarnessState};
use crate::link::threads::{ListItem, Mark};
use crate::list::items::{Runs, items, section_of};
use crate::list::model::{self, SectionKey, sections};
use crate::store::record::{GroupId, Record};
use crate::store::tests::support::record;
use crate::store::tree::Place;
use crate::thread::ThreadId;

fn fake() -> Harness {
    Harness {
        id: "claude".to_string(),
        name: "Fake agent".to_string(),
        colour: String::new(),
        icon: None,
        install_command: String::new(),
        sign_in_command: String::new(),
        min_version: String::new(),
        steering: false,
        images: false,
        harness_tools: true,
        forking: true,
        small_room: None,
        modes: Vec::new(),
        state: HarnessState::Missing,
    }
}

fn draft(id: u64, folder: &str) -> Record {
    let mut draft = record(id, folder);
    (draft.started, draft.session, draft.title) = (false, None, None);
    draft
}

#[test]
fn threads_stand_by_folder_with_the_latest_used_first() {
    let list = listed(&two_folders());

    assert_eq!(keys(&list), ["f:/work/a", "t:3", "t:1", "f:/work/b", "t:2"]);
    assert_eq!(
        list[0].item,
        ListItem::Section {
            name: "a".to_string(),
            tooltip: Some("/work/a".to_string()),
            folder: Some("/work/a".to_string()),
            count: 2,
            is_collapsed: false,
            mark: Mark::None,
        }
    );
}

#[test]
fn a_closed_folder_sends_its_header_and_none_of_its_threads() {
    let mut saved = two_folders();
    saved.collapsed_folders = vec![path("/work/a")];

    let list = listed(&saved);

    assert_eq!(keys(&list), ["f:/work/a", "f:/work/b", "t:2"]);
    assert!(matches!(
        list[0].item,
        ListItem::Section {
            count: 2,
            is_collapsed: true,
            ..
        }
    ));
}

#[test]
fn a_draft_is_a_row_of_its_folder_named_after_its_text() {
    let mut saved = two_folders();
    saved.threads.push(draft(4, "/work/b"));

    let list = listed(&saved);
    assert_eq!(keys(&list)[3..], ["f:/work/b", "t:4", "t:2"]);
    let row = thread(&list, 4);
    assert_eq!(row.title, "New thread");
    assert!(row.is_draft && !row.has_session && !row.has_unsent && !row.asks_before_removal);

    saved.threads[3].unsent.text = "\n  Fix the build\nand the tests".to_string();
    let list = listed(&saved);
    let row = thread(&list, 4);
    assert_eq!(row.title, "Fix the build");
    assert!(row.has_unsent && row.asks_before_removal);
}

#[test]
fn a_row_says_its_agent_and_whether_this_version_knows_it() {
    let mut saved = two_folders();
    saved.threads[1].harness = "other".to_string();
    saved.threads[1].title = Some("  ".to_string());

    let list = items(
        &sections(&saved, &[fake()], &|_| model::Mark::None),
        &saved.groups,
        &Runs::new(),
    );

    let known = thread(&list, 1);
    assert_eq!((known.agent.as_str(), known.used), ("Fake agent", 1));
    assert!(known.unavailable.is_none() && known.has_session);
    let unknown = thread(&list, 2);
    assert_eq!(
        (unknown.agent.as_str(), unknown.title.as_str()),
        ("other", "Untitled thread")
    );
    assert_eq!(
        unknown.unavailable.as_deref(),
        Some("This version of Harness does not know the agent other.")
    );
}

#[test]
fn a_thread_under_another_has_its_level_and_names_a_folder_of_its_own() {
    let mut saved = two_folders();
    let placed = saved.place(ThreadId(2), Place::Under(ThreadId(1)));
    placed.expect("a place under the first thread");

    let list = listed(&saved);

    assert_eq!(keys(&list), ["f:/work/a", "t:3", "t:1", "t:2"]);
    let below = thread(&list, 2);
    assert_eq!((below.level, below.folder.as_deref()), (1, Some("b")));
    let above = thread(&list, 1);
    assert_eq!((above.level, above.folder.as_deref()), (0, None));
    assert!(above.asks_before_removal);
}

#[test]
fn threads_of_an_own_group_and_settled_ones_are_where_they_are_today() {
    let mut saved = two_folders();
    let group = saved.add_group("Release".to_string());
    saved.move_thread(ThreadId(2), Some(group));
    saved.settle(&[ThreadId(3)]);

    let list = listed(&saved);

    let own = format!("g:{}", group.0);
    assert_eq!(keys(&list), [own.as_str(), "t:2", "f:/work/a", "t:1"]);
    assert_eq!(thread(&list, 2).folder.as_deref(), Some("b"));
}

#[test]
fn the_key_of_a_section_leads_back_to_it() {
    let folder = SectionKey::Folder(path("/work/a: b"));

    assert_eq!(section_of("f:/work/a: b"), Some(folder));
    assert_eq!(section_of("g:7"), Some(SectionKey::Group(GroupId(7))));
    assert_eq!(section_of("g:x"), None);
    assert_eq!(section_of("t:1"), None);
}
