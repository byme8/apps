use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use super::history::{Change, Content, DROPPED, Data, Draft, FileChange, History, Kind, Op, Step};
use super::history_budget::fit;
use super::history_compare::{Context, Outcome, compare};
use super::history_restore::{Plan, Target, plan};
use super::history_scan::{self, common_dir, git_dir};
use super::history_write::{Report, apply};
use super::test_repo::TestRepo;

pub struct Track {
    root: PathBuf,
    pub history: History,
}

impl Track {
    pub fn start(root: PathBuf) -> Self {
        let scan = history_scan::read(&root).unwrap();
        let Outcome::Settled(known, None) = compare(&root, None, scan, Context::default()).unwrap()
        else {
            panic!("the first comparison is the baseline");
        };
        let history = History::new(*known, 0);
        Track { root, history }
    }

    pub fn look(&mut self, op: Option<Op>) -> Option<&Step> {
        let scan = history_scan::read(&self.root).unwrap();
        let context = Context { op, away: false };
        let Outcome::Settled(known, draft) =
            compare(&self.root, Some(&self.history.known), scan, context).unwrap()
        else {
            panic!("git is not running");
        };
        self.history.known = known.into();
        let id = self.history.steps.len() as u64 + 1;
        self.history.push(id, 0, draft?);
        self.history.steps.last()
    }

    pub fn paths(&mut self) -> Vec<String> {
        let step = self.look(None).expect("a step");
        step.changes.iter().map(|c| c.path.clone()).collect()
    }

    pub fn plan(&self, target: &Target) -> Option<Plan> {
        plan(&self.history, target).ok()
    }

    pub fn everything(&self) -> Option<Plan> {
        self.plan(&Target::Start(self.history.steps.first().map(|s| s.id)))
    }

    pub fn restore(&mut self, plan: &Plan) -> Vec<String> {
        let Report { done, failed } = apply(&self.root, plan, &self.history.known).unwrap();
        let (label, files) = ("Restored".to_string(), done);
        self.look(Some(Op::Restore { label, files }));
        failed
    }

    fn later(&mut self) {
        let at = SystemTime::now() + Duration::from_secs(60);
        Arc::make_mut(&mut self.history.known).at = Some(at);
    }
}

fn last(track: &Track) -> &FileChange {
    &track.history.steps.last().unwrap().changes[0]
}

// TEST_POINT: the order of unstaged work is the feature; staging must not add noise and a commit must be named.
#[test]
fn saves_are_steps_staging_is_not_and_a_commit_is_named() {
    let r = TestRepo::new("history_steps");
    r.commit_file("a.txt", "1\n", "base");
    let mut track = Track::start(r.path.clone());
    r.write("a.txt", "2\n");
    assert_eq!(track.paths(), ["a.txt"]);
    r.write("a.txt", "3\n");
    r.write("b.txt", "new\n");
    assert_eq!(track.paths(), ["a.txt", "b.txt"]);
    r.git(&["add", "-A"]);
    assert!(track.look(None).is_none());
    r.git(&["commit", "-q", "-m", "Fix"]);
    let step = track.look(None).unwrap();
    assert_eq!(
        (step.kind, step.title().as_str()),
        (Kind::Git, "Committed: Fix")
    );
    assert!(step.changes.is_empty());
}

// TEST_POINT: on Windows and macOS both spellings open the same file; seeing only an added one made a restore delete the folder.
#[test]
fn a_folder_renamed_in_case_keeps_its_files_after_a_restore() {
    let r = TestRepo::new("history_case");
    r.commit_file("Src/a.txt", "1\n", "base");
    let mut track = Track::start(r.path.clone());
    r.git(&["mv", "Src", "tmp"]);
    r.git(&["mv", "tmp", "src"]);
    assert_eq!(track.paths(), ["Src/a.txt", "src/a.txt"]);
    assert_eq!(last(&track).change(), Change::Deleted);
    let plan = track.everything().unwrap();
    assert!(track.restore(&plan).is_empty());
    let text = std::fs::read_to_string(r.path.join("Src/a.txt")).unwrap();
    assert_eq!(text, "1\n");
}

// TEST_POINT: a linked worktree reads the main repository's exclude file; missing its change made an old file look new, and a restore deleted it.
#[test]
fn a_file_unignored_by_the_shared_exclude_file_is_not_new() {
    let r = TestRepo::new("history_exclude");
    r.commit_file("a.txt", "1\n", "base");
    r.git(&["worktree", "add", "-q", "../side"]);
    let exclude = r.path.join(".git/info/exclude");
    std::fs::create_dir_all(exclude.parent().unwrap()).unwrap();
    std::fs::write(&exclude, "local.env\n").unwrap();
    let side = r.path.parent().unwrap().join("side");
    std::fs::write(side.join("local.env"), "KEY=1\n").unwrap();
    let mut track = Track::start(side.clone());
    std::fs::write(&exclude, "").unwrap();
    assert_eq!(track.paths(), ["local.env"]);
    assert!(last(&track).before.hidden());
    assert!(track.everything().is_none());
}

// TEST_POINT: git never lists an ignored .gitignore, so only the age of the files tells that they were there before.
#[test]
fn an_untouched_file_that_becomes_visible_is_left_by_a_restore() {
    let r = TestRepo::new("history_unseen");
    r.commit_file("a.txt", "1\n", "base");
    r.write("tool/.gitignore", "*\n");
    r.write("tool/keep.txt", "keep\n");
    let mut track = Track::start(r.path.clone());
    track.later();
    std::fs::remove_file(r.path.join("tool/.gitignore")).unwrap();
    assert_eq!(track.paths(), ["tool/keep.txt"]);
    assert!(last(&track).before.hidden());
    assert_eq!(last(&track).change(), Change::Added);
    r.write("a.txt", "2\n");
    track.look(None).unwrap();
    let plan = track.everything().unwrap();
    assert!(track.restore(&plan).is_empty());
    assert!(r.path.join("tool/keep.txt").exists());
}

// TEST_POINT: a rename keeps the old file times; the new name must still count as new or a restore would leave both names.
#[test]
fn a_renamed_untracked_file_is_new_under_its_new_name() {
    let r = TestRepo::new("history_rename");
    r.commit_file("a.txt", "1\n", "base");
    r.write("old.txt", "note\n");
    let mut track = Track::start(r.path.clone());
    track.later();
    std::fs::rename(r.path.join("old.txt"), r.path.join("new.txt")).unwrap();
    assert_eq!(track.paths(), ["new.txt", "old.txt"]);
    assert!(last(&track).before.is_absent());
    let plan = track.everything().unwrap();
    assert!(track.restore(&plan).is_empty());
    assert!(r.path.join("old.txt").exists() && !r.path.join("new.txt").exists());
}

// TEST_POINT: git refuses a path beyond a link, and one refused path used to fail every later comparison.
#[test]
fn a_recorded_folder_replaced_by_a_link_does_not_stop_recording() {
    let r = TestRepo::new("history_link");
    r.commit_file("a.txt", "1\n", "base");
    r.write("data/x.json", "{}\n");
    let mut track = Track::start(r.path.clone());
    let (inside, outside) = (
        r.path.join("data"),
        r.path.parent().unwrap().join("outside"),
    );
    std::fs::rename(&inside, &outside).unwrap();
    #[cfg(windows)]
    let linked = std::os::windows::fs::symlink_dir(&outside, &inside);
    #[cfg(unix)]
    let linked = std::os::unix::fs::symlink(&outside, &inside);
    linked.expect("creating a link needs Windows' developer mode");
    assert_eq!(track.paths(), ["data/x.json"]);
    assert_eq!(last(&track).change(), Change::Deleted);
    r.write("a.txt", "2\n");
    assert_eq!(track.paths(), ["a.txt"]);
}

// TEST_POINT: an unresolved `..` made a submodule's git folder look like it was inside the repository, so nobody watched it.
#[test]
fn a_relative_git_folder_is_resolved_and_a_worktree_finds_the_shared_one() {
    let r = TestRepo::new("history_gitdir");
    let sub = r.path.join("sub");
    r.write("sub/.git", "gitdir: ../.git/modules/sub\n");
    assert_eq!(git_dir(&sub), r.path.join(".git/modules/sub"));
    assert!(!git_dir(&sub).starts_with(&sub));
    r.commit_file("a.txt", "1\n", "base");
    r.git(&["worktree", "add", "-q", "../side"]);
    let side = r.path.parent().unwrap().join("side");
    let shared = |dir: PathBuf| dir.canonicalize().unwrap();
    assert_eq!(shared(common_dir(&side)), shared(r.path.join(".git")));
}

// TEST_POINT: one noisy file must pay for the memory it uses, oldest content first, before any other file loses history.
#[test]
fn over_the_budget_the_heaviest_path_loses_its_oldest_contents() {
    let held = |id: &str, len: usize| Content {
        ids: vec![id.into()],
        data: Data::Held(vec![0; len].into()),
        mode: None,
    };
    let mut history = History::new(Default::default(), 0);
    let saves = [
        ("noisy", "n1", 100),
        ("quiet", "q1", 50),
        ("noisy", "n2", 100),
        ("noisy", "n3", 100),
    ];
    for (i, (path, id, len)) in saves.into_iter().enumerate() {
        let change = FileChange {
            path: path.into(),
            before: Content::absent(),
            after: held(id, len),
        };
        let draft = Draft {
            kind: Kind::Edit,
            label: String::new(),
            changes: vec![change],
        };
        history.push(i as u64, 0, draft);
    }
    fit(&mut [&mut history], 200);
    let dropped = |s: &Step| matches!(s.changes[0].after.data, Data::Missing(DROPPED));
    let dropped: Vec<bool> = history.steps.iter().map(dropped).collect();
    assert_eq!(dropped, [true, false, true, false]);
}
