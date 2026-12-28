use super::words::named;
use crate::link::threads::Dialog;
use crate::list::words::{Asked, Below};

fn below(id: u64, working: bool, unsent: bool, settled: bool) -> Below {
    Below {
        thread: named(id),
        working,
        unsent,
        settled,
    }
}

fn told(asked: &Asked) -> (String, Vec<String>, Vec<Option<String>>, bool) {
    match asked.dialog(1) {
        Dialog::Confirm {
            confirm,
            sentences,
            listed,
            is_destructive,
            ..
        } => {
            let states = listed.into_iter().map(|listed| listed.state).collect();
            (confirm, sentences, states, is_destructive)
        }
        _ => panic!("a question"),
    }
}

fn removing(working: bool, below: Vec<Below>) -> Asked {
    Asked::RemoveTree {
        thread: named(1),
        working,
        unsent: false,
        below,
    }
}

fn settling(below: Vec<Below>) -> Asked {
    Asked::SettleTree {
        thread: named(1),
        below,
    }
}

#[test]
fn a_tree_of_two_is_told_in_the_singular() {
    let quiet = removing(false, vec![below(2, false, false, false)]);
    let stay = "1 thread is below it. When you remove only this one, it stays and takes its place.";
    let erases = "What is removed is erased for good.";
    let (confirm, sentences, states, is_destructive) = told(&quiet);
    assert_eq!((confirm.as_str(), is_destructive), ("Remove both", true));
    assert_eq!(
        (sentences, states),
        (vec![stay.into(), erases.into()], vec![None])
    );

    let costly = removing(true, vec![below(2, true, true, true)]);
    let works = "Thread 1 is still working. Removing stops it.";
    let costs = "Removing it too stops it and deletes text that is not sent.";
    let (_, sentences, states, _) = told(&costly);
    assert_eq!(sentences, [works, stay, costs, erases]);
    assert_eq!(states, [Some("working, unsent text, settled".to_string())]);
}

#[test]
fn settling_counts_only_what_rests() {
    let rests = |id| below(id, false, false, false);
    let works = |id| below(id, true, false, false);
    let confirm = |below| told(&settling(below)).0;
    assert_eq!(confirm(vec![rests(2)]), "Settle both");
    assert_eq!(confirm(vec![rests(2), rests(3)]), "Settle all 3");
    assert_eq!(confirm(vec![rests(2), works(3)]), "Settle 2");
    let (_, sentences, _, is_destructive) = told(&settling(vec![rests(2)]));
    let stays = "1 thread below it stays if you settle only this one.";
    let kept = "Settled threads are kept behind \u{201C}Settled\u{201D}.";
    assert_eq!(sentences, [stays, kept]);
    assert!(!is_destructive);
}

#[test]
fn deleting_a_group_says_where_its_threads_go() {
    let sentences = |threads| {
        let name = "Release".to_string();
        told(&Asked::DeleteGroup { name, threads }).1
    };
    assert_eq!(sentences(0), ["Its notes are deleted."]);
    let one = "Its notes are deleted. Its thread stays and goes back to its folder.";
    assert_eq!(sentences(1), [one]);
}
