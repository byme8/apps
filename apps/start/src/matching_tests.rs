use super::*;

const NOW: u64 = 10_000_000;

fn cand<'a>(name: &'a str, launches: u64, user: bool, runs: Vec<Run<'a>>) -> Candidate<'a> {
    Candidate {
        name,
        launches,
        last_used: NOW,
        user,
        runs,
    }
}

fn names<'a>(c: &[Candidate<'a>], query: &str) -> Vec<&'a str> {
    rank(query, c, NOW)
        .into_iter()
        .map(|(i, _)| c[i].name)
        .collect()
}

// TEST_POINT: "note" must find Notepad and Notes but not an unrelated name
#[test]
fn note_finds_notes_not_defrag() {
    assert!(score("note", "Notepad").is_some());
    assert!(score("note", "Notes").is_some());
    assert_eq!(score("note", "Defragment and Optimize Drives"), None);
}

// TEST_POINT: initials let "vsc" reach Visual Studio Code
#[test]
fn initials_find_vscode() {
    assert_eq!(score("vsc", "Visual Studio Code"), Some(Score::Initials));
}

// TEST_POINT: the documented tier order prefix > word start > substring > initials
#[test]
fn tiers_are_ordered() {
    let prefix = score("note", "Notepad").unwrap();
    let word = score("pad", "Note Pad").unwrap();
    let sub = score("tep", "Notepad").unwrap();
    let init = score("vsc", "Visual Studio Code").unwrap();
    assert_eq!(
        (prefix, word, sub, init),
        (
            Score::Prefix,
            Score::WordStart,
            Score::Substring,
            Score::Initials
        )
    );
    assert!(prefix > word && word > sub && sub > init);
}

// TEST_POINT: best_of takes the strongest score across aliases
#[test]
fn best_of_takes_max() {
    assert_eq!(
        best_of("vsc", &["Code", "Visual Studio Code", "vscode"]),
        Some(Score::Prefix)
    );
}

// TEST_POINT: a past run of "no" lifts Notepad for the shorter and longer queries
#[test]
fn history_reorders_for_prefixes_of_the_run_query() {
    let run = || {
        vec![Run {
            query: "no",
            count: 1,
            last: NOW,
        }]
    };
    let c = [
        cand("Notebook", 0, false, vec![]),
        cand("Notepad", 1, false, run()),
    ];
    assert_eq!(names(&c, "n")[0], "Notepad");
    assert_eq!(names(&c, "not")[0], "Notepad");
    let plain = [
        cand("Notebook", 0, false, vec![]),
        cand("Notepad", 0, false, vec![]),
    ];
    assert_eq!(names(&plain, "not")[0], "Notebook");
}

// TEST_POINT: history must never make a non-matching item appear
#[test]
fn history_never_lifts_non_matches() {
    let runs = vec![Run {
        query: "no",
        count: 99,
        last: NOW,
    }];
    let c = [
        cand("Zebra", 99, false, runs),
        cand("Notepad", 0, false, vec![]),
    ];
    assert_eq!(names(&c, "no"), ["Notepad"]);
}

// TEST_POINT: empty query orders by frecency and keeps user commands visible above unused apps
#[test]
fn empty_query_orders_by_frecency() {
    let old = NOW - 60 * 86_400;
    let c = [
        cand("Alpha", 0, false, vec![]),
        cand("Beta", 5, false, vec![]),
        Candidate {
            name: "Gamma",
            launches: 1,
            last_used: old,
            user: false,
            runs: vec![],
        },
        cand("Zed", 0, true, vec![]),
    ];
    assert_eq!(names(&c, ""), ["Beta", "Gamma", "Zed", "Alpha"]);
}
