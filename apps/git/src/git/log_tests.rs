use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use super::cmd::{self, StreamEnd};
use super::log::{LogEvent, LogScope, spawn_log};
use super::record::LabelKind;
use super::search::{Pickaxe, search_changes};
use super::test_repo::TestRepo;

fn collect(r: &TestRepo, scope: LogScope) -> (Vec<super::record::Commit>, usize, StreamEnd) {
    let (tx, rx) = mpsc::channel();
    let _handle = spawn_log(r.path.clone(), scope, move |e| {
        let _ = tx.send(e);
    });
    let (mut commits, mut chunks) = (Vec::new(), 0);
    loop {
        match rx
            .recv_timeout(Duration::from_secs(20))
            .expect("log stalled")
        {
            LogEvent::Chunk(c) => {
                chunks += 1;
                commits.extend(c);
            }
            LogEvent::Done(end) => return (commits, chunks, end.unwrap()),
        }
    }
}

#[test]
fn log_all_excludes_stash_and_includes_detached_head() {
    let r = TestRepo::new("log");
    r.commit_file("f.txt", "0\n", "base");
    r.checkout_new("topic", "main");
    r.commit_file("t.txt", "1\n", "on-topic");
    r.git(&["tag", "-a", "v1", "-m", "t"]);
    r.git(&["checkout", "-q", "main"]);
    r.write("f.txt", "dirty\n");
    r.git(&["stash", "push", "-q", "-m", "stashed work"]);
    r.git(&["checkout", "-q", "--detach"]);
    r.commit_file("d.txt", "1\n", "detached");

    let (commits, chunks, end) = collect(&r, LogScope::All);
    assert_eq!(end, StreamEnd::Done);
    assert!(chunks >= 1);
    let mut subjects: Vec<&str> = commits.iter().map(|c| c.subject.as_str()).collect();
    subjects.sort();
    assert_eq!(subjects, ["base", "detached", "on-topic"]);
    assert!(
        !commits
            .iter()
            .flat_map(|c| &c.refs)
            .any(|l| l.kind == LabelKind::Other)
    );
    let tip = commits.iter().find(|c| c.subject == "on-topic").unwrap();
    assert!(
        tip.refs
            .iter()
            .any(|l| l.name == "v1" && l.kind == LabelKind::Tag)
    );
}

#[test]
fn log_of_empty_repo_is_done() {
    let r = TestRepo::new("log_empty");
    let (commits, _, end) = collect(&r, LogScope::All);
    assert!(commits.is_empty());
    assert_eq!(end, StreamEnd::Done);
}

#[test]
fn log_revs_scope_limits_the_walk() {
    let r = TestRepo::new("log_revs");
    r.commit_file("f.txt", "0\n", "base");
    r.checkout_new("topic", "main");
    r.commit_file("t.txt", "1\n", "on-topic");
    let (commits, _, _) = collect(&r, LogScope::Revs(vec!["main".into()]));
    assert_eq!(commits.len(), 1);
}

#[test]
fn cancelling_a_running_stream_returns_promptly() {
    let r = TestRepo::new("cancel");
    r.commit_file("f.txt", "0\n", "base");
    let mut stream = String::from("reset refs/heads/big\nfrom refs/heads/main\n");
    for i in 0..3000 {
        stream += &format!(
            "commit refs/heads/big\ncommitter T <t@example.com> {} +0000\ndata 1\nc\n",
            1_700_000_000 + i
        );
    }
    r.git_stdin(&["fast-import", "--quiet"], stream.as_bytes());

    let cancel = AtomicBool::new(false);
    let started = Instant::now();
    let end = std::thread::scope(|s| {
        s.spawn(|| {
            std::thread::sleep(Duration::from_millis(100));
            cancel.store(true, Ordering::Relaxed);
        });
        cmd::stream_records(&r.path, &["log", "-z", "big"], &cancel, |_| {
            std::thread::sleep(Duration::from_millis(5))
        })
    });
    assert_eq!(end.unwrap(), StreamEnd::Cancelled);
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "took {:?}",
        started.elapsed()
    );
}

#[test]
fn pickaxe_regex_and_text_find_the_right_commits() {
    let r = TestRepo::new("search");
    r.commit_file("a.txt", "alpha one\n", "add alpha");
    r.commit_file("a.txt", "beta two\n", "swap to beta");
    r.commit_file("b.txt", "gamma\n", "add gamma");
    let never = AtomicBool::new(false);
    let find = |pattern: &str, mode| {
        let (found, end) = search_changes(&r.path, "main", pattern, mode, &never).unwrap();
        assert_eq!(end, StreamEnd::Done);
        let mut s: Vec<String> = found.into_iter().map(|c| c.subject).collect();
        s.sort();
        s
    };
    assert_eq!(find("be.a", Pickaxe::Regex), ["swap to beta"]);
    assert_eq!(find("alpha", Pickaxe::Regex), ["add alpha", "swap to beta"]);
    assert_eq!(find("gamma", Pickaxe::Text), ["add gamma"]);
    assert_eq!(find("be.a", Pickaxe::Text), Vec::<String>::new());
    assert_eq!(find("nothing-here", Pickaxe::Text), Vec::<String>::new());
}
