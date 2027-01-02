mod boards;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::support::record;
use crate::list::model::{Mark, Section, SectionKey, sections};
use crate::store::groups::NameProblem;
use crate::store::record::{GroupId, Saved};
use crate::thread::ThreadId;

const FOLDERS: [&str; 3] = ["/work/a", "/work/b", "/other/a"];
const NAMES: [&str; 4] = ["Release", "release", "Ideas", " Later "];
const THREADS: u64 = 6;

struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % sides as u64) as usize
    }
}

fn saved() -> Saved {
    let mut saved = Saved::default();
    for id in 1..=THREADS {
        let folder = FOLDERS[id as usize % FOLDERS.len()];
        saved.threads.push(record(id, folder));
    }
    saved.next = THREADS + 1;
    saved
}

fn listed(saved: &Saved) -> Vec<Section> {
    sections(saved, &[], &|_| Mark::None)
}

fn assert_each_thread_listed_once(saved: &Saved) {
    let shown = listed(saved);
    let ids: Vec<ThreadId> = shown
        .iter()
        .flat_map(|s| s.rows.iter().map(|row| row.id))
        .collect();
    let unique: HashSet<ThreadId> = ids.iter().copied().collect();

    assert_eq!(
        ids.len(),
        saved.threads.len(),
        "a thread is missing or listed twice"
    );
    assert_eq!(unique.len(), ids.len());
    for section in &shown {
        match &section.key {
            SectionKey::Group(id) => assert!(saved.groups.iter().any(|group| group.id == *id)),
            SectionKey::Folder(_) => assert!(!section.rows.is_empty()),
            SectionKey::Settled => panic!("settled threads in the thread list"),
        }
    }
    let names: HashSet<String> = saved.groups.iter().map(|g| g.name.to_lowercase()).collect();
    assert_eq!(names.len(), saved.groups.len(), "two groups share a name");
}

fn step(saved: &mut Saved, dice: &mut Dice) {
    let thread = ThreadId(1 + dice.roll(THREADS as usize + 1) as u64);
    let group = saved
        .groups
        .get(dice.roll(saved.groups.len() + 1))
        .map(|g| g.id);

    match dice.roll(6) {
        0 => {
            if let Ok(name) = saved.check_name(NAMES[dice.roll(NAMES.len())], None) {
                saved.add_group(name);
            }
        }
        1 => {
            let wanted = NAMES[dice.roll(NAMES.len())];
            if let Some(id) = group.filter(|id| saved.check_name(wanted, Some(*id)).is_ok()) {
                saved.rename_group(id, wanted.to_string());
            }
        }
        2 => saved.move_group(group.unwrap_or(GroupId(999)), dice.roll(5) as isize - 2),
        3 => group.into_iter().for_each(|id| saved.delete_group(id)),
        _ => {
            let unknown = (dice.roll(3) == 0).then_some(GroupId(999));
            saved.move_thread(thread, group.or(unknown));
        }
    }
}

#[test]
fn no_thread_is_listed_twice_or_missing_after_any_sequence_of_group_changes() {
    // TEST_POINT: R13, a thread is in exactly one place whatever the user did with groups
    for seed in 1..=8_u64 {
        let mut saved = saved();
        let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));

        for _ in 0..400 {
            step(&mut saved, &mut dice);
            assert_each_thread_listed_once(&saved);
        }
    }
}

#[test]
fn deleting_a_group_returns_its_threads_to_their_folder_groups() {
    // TEST_POINT: R13, Delete needs no confirmation because it loses no thread
    let mut saved = saved();
    let group = saved.add_group("Release".to_string());
    saved.move_thread(ThreadId(1), Some(group));
    saved.move_thread(ThreadId(2), Some(group));

    let inside = listed(&saved)
        .into_iter()
        .find(|s| s.key == SectionKey::Group(group));
    assert_eq!(inside.map(|section| section.rows.len()), Some(2));

    saved.delete_group(group);

    let shown = listed(&saved);
    assert!(
        shown
            .iter()
            .all(|section| matches!(section.key, SectionKey::Folder(_)))
    );
    assert_eq!(
        shown.iter().map(|s| s.rows.len()).sum::<usize>(),
        THREADS as usize
    );
}

#[test]
fn an_empty_custom_group_stays_and_an_empty_folder_group_disappears() {
    // TEST_POINT: stage 5, a group the user made is theirs until deleted, a folder group is derived
    let mut saved = saved();
    let group = saved.add_group("Ideas".to_string());
    saved
        .threads
        .retain(|record| record.folder != Path::new("/work/a"));

    let shown = listed(&saved);

    assert!(
        shown
            .iter()
            .any(|s| s.key == SectionKey::Group(group) && s.rows.is_empty())
    );
    assert!(
        !shown
            .iter()
            .any(|s| s.key == SectionKey::Folder(PathBuf::from("/work/a")))
    );
}

#[test]
fn empty_and_taken_names_are_refused_and_a_name_is_trimmed() {
    // TEST_POINT: stage 5, a group name is never empty and never shared, whatever its case
    let mut saved = saved();
    let release = saved.add_group("  Release ".to_string());

    assert_eq!(saved.check_name("   ", None), Err(NameProblem::Empty));
    assert_eq!(saved.check_name("RELEASE", None), Err(NameProblem::Taken));
    assert_eq!(
        saved.check_name("Release", Some(release)),
        Ok("Release".to_string())
    );
    assert_eq!(saved.check_name(" Ideas ", None), Ok("Ideas".to_string()));
    assert_eq!(saved.groups[0].name, "Release");
}

#[test]
fn a_thread_cannot_be_moved_into_a_group_that_does_not_exist() {
    // TEST_POINT: R13, a stale group id must not hide a thread from every list
    let mut saved = saved();

    saved.move_thread(ThreadId(1), Some(GroupId(77)));

    assert_eq!(saved.threads[0].group, None);
    assert_each_thread_listed_once(&saved);
}

#[test]
fn a_thread_that_names_a_missing_group_is_listed_in_its_folder_and_repaired() {
    // TEST_POINT: stage 5, a file edited by hand or damaged must not lose a thread
    let mut saved = saved();
    saved.threads[0].group = Some(GroupId(77));

    assert_each_thread_listed_once(&saved);
    saved.repair();

    assert_eq!(saved.threads[0].group, None);
}
