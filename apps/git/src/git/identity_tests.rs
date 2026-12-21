use std::path::Path;
use std::sync::Mutex;

use super::identity::{self, EMAIL_KEY, NAME_KEY};
use super::test_repo::TestRepo;

static GLOBAL_CONFIG: Mutex<()> = Mutex::new(());

struct Global {
    previous: Option<std::ffi::OsString>,
    _guard: std::sync::MutexGuard<'static, ()>,
}

impl Global {
    fn with(file: &Path) -> Self {
        let guard = GLOBAL_CONFIG.lock().unwrap_or_else(|e| e.into_inner());
        let previous = std::env::var_os("GIT_CONFIG_GLOBAL");
        // SAFETY: callers build a TestRepo first, so the shared isolation Once has finished, and every
        // test that changes this variable holds GLOBAL_CONFIG; the dev tools run tests single-threaded.
        unsafe { std::env::set_var("GIT_CONFIG_GLOBAL", file) };
        Self {
            previous,
            _guard: guard,
        }
    }
}

impl Drop for Global {
    fn drop(&mut self) {
        // SAFETY: same invariant as Global::with.
        unsafe {
            match &self.previous {
                Some(v) => std::env::set_var("GIT_CONFIG_GLOBAL", v),
                None => std::env::remove_var("GIT_CONFIG_GLOBAL"),
            }
        }
    }
}

fn global_file(repo: &TestRepo, body: &str) -> std::path::PathBuf {
    let file = repo
        .path
        .parent()
        .unwrap()
        .join("isolated-global.gitconfig");
    std::fs::write(&file, body).unwrap();
    file
}

#[test]
fn read_reports_local_and_inherited_global_scopes() {
    // TEST_POINT: the dialog shows where each value comes from; a global value must read as "global", not local.
    let repo = TestRepo::new("identity_read");
    let file = global_file(
        &repo,
        "[user]\n\tname = Global Name\n\temail = g@example.com\n",
    );
    let _global = Global::with(&file);
    let read = identity::read(&repo.path);
    assert!(read.repo);
    let name = read.name.unwrap();
    assert_eq!(
        (name.value.as_str(), name.scope.as_str()),
        ("Global Name", "global")
    );
    assert!(!name.is_local());
    repo.git(&["config", "--local", NAME_KEY, "Local Name"]);
    let read = identity::read(&repo.path);
    let name = read.name.unwrap();
    assert_eq!(
        (name.value.as_str(), name.scope.as_str()),
        ("Local Name", "local")
    );
    assert!(name.is_local());
    assert_eq!(read.email.unwrap().scope, "global");
}

#[test]
fn read_outside_a_repository_is_not_a_repo() {
    // TEST_POINT: the dialog disables editing for a folder that is not a repository.
    let repo = TestRepo::new("identity_norepo");
    let plain = repo.path.parent().unwrap().join("plain");
    std::fs::create_dir_all(&plain).unwrap();
    assert!(!identity::read(&plain).repo);
}

#[test]
fn write_local_sets_both_values() {
    // TEST_POINT: saving the dialog stores name and email in the repository's own config.
    let repo = TestRepo::new("identity_write");
    let out = identity::write_local(&repo.path, " Ann ", "ann@example.com ").unwrap();
    assert_eq!(out.name.as_ref().unwrap().value, "Ann");
    assert_eq!(out.email.as_ref().unwrap().value, "ann@example.com");
    assert!(out.name.unwrap().is_local() && out.email.unwrap().is_local());
    assert_eq!(repo.git(&["config", "--local", "--get", NAME_KEY]), "Ann");
    assert_eq!(
        repo.git(&["config", "--local", "--get", EMAIL_KEY]),
        "ann@example.com"
    );
}

#[test]
fn empty_field_unsets_local_so_global_applies_again() {
    // TEST_POINT: clearing a field must fall back to the global identity, not store an empty local value.
    let repo = TestRepo::new("identity_unset");
    let file = global_file(
        &repo,
        "[user]\n\tname = Global Name\n\temail = g@example.com\n",
    );
    let _global = Global::with(&file);
    identity::write_local(&repo.path, "Ann", "ann@example.com").unwrap();
    let out = identity::write_local(&repo.path, "", "ann@example.com").unwrap();
    let name = out.name.unwrap();
    assert_eq!(
        (name.value.as_str(), name.scope.as_str()),
        ("Global Name", "global")
    );
    assert_eq!(out.email.unwrap().scope, "local");
    let out = identity::write_local(&repo.path, "", "  ").unwrap();
    assert_eq!(out.email.unwrap().scope, "global");
}

#[test]
fn empty_field_with_nothing_set_is_not_an_error() {
    // TEST_POINT: unsetting a key that was never set exits 5 in git; the dialog must treat that as success.
    let repo = TestRepo::new("identity_unset_none");
    let out = identity::write_local(&repo.path, "", "").unwrap();
    assert!(out.name.as_ref().is_none_or(|s| !s.is_local()));
}

#[test]
fn worktree_scoped_value_is_written_with_worktree_flag() {
    // TEST_POINT: a value kept in config.worktree must be replaced there, not shadowed by a new local value.
    let repo = TestRepo::new("identity_worktree");
    repo.commit_file("a.txt", "a", "first");
    repo.git(&["config", "extensions.worktreeConfig", "true"]);
    let linked = repo.path.parent().unwrap().join("linked");
    repo.git(&[
        "worktree",
        "add",
        "-q",
        "-b",
        "side",
        linked.to_str().unwrap(),
    ]);
    let probe = super::cmd::output(&linked, &["config", "--worktree", NAME_KEY, "Wt Name"]);
    if probe.is_err() {
        eprintln!("skipped: this git does not support config --worktree");
        return;
    }
    let before = identity::read(&linked);
    assert_eq!(before.name.as_ref().unwrap().scope, "worktree");
    let out = identity::write_local(&linked, "Wt New", "wt@example.com").unwrap();
    let name = out.name.unwrap();
    assert_eq!(
        (name.value.as_str(), name.scope.as_str()),
        ("Wt New", "worktree")
    );
    assert_eq!(
        repo.git(&["config", "--local", "--get-all", EMAIL_KEY]),
        "wt@example.com"
    );
    assert!(
        super::cmd::output_codes(&repo.path, &["config", "--local", "--get", NAME_KEY], &[1])
            .is_ok()
    );
}
