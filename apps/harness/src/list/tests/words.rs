use crate::link::threads::{Dialog, Listed};
use crate::list::words::{Asked, Named, checked_name, name_dialog};
use crate::store::tests::support::record;

pub(super) fn named(id: u64) -> Named {
    Named::of(&record(id, "/work/project"))
}

fn confirm(title: &str, confirm: &str, sentences: &[&str]) -> Dialog {
    Dialog::Confirm {
        number: 3,
        title: title.to_string(),
        about: None,
        sentences: sentences.iter().map(|one| one.to_string()).collect(),
        listed: Vec::new(),
        confirm: confirm.to_string(),
        only_this: None,
        is_destructive: true,
    }
}

fn removing(working: bool, unsent: bool) -> Dialog {
    let thread = named(1);
    let asked = Asked::Remove {
        thread,
        working,
        unsent,
    };
    asked.dialog(3)
}

fn about_thread(mut dialog: Dialog) -> Dialog {
    if let Dialog::Confirm { about, .. } = &mut dialog {
        *about = Some("Thread 1 — project".to_string());
    }
    dialog
}

#[test]
fn removing_says_what_is_stopped_and_what_is_lost() {
    let works = "Thread 1 is still working. Removing stops it.";
    let holds = "It holds text you have not sent. The text is deleted.";
    let erases = "Its conversation is erased for good.";
    let asks = |said: &[&str]| about_thread(confirm("Remove this thread?", "Remove", said));

    assert_eq!(removing(true, false), asks(&[works, erases]));
    assert_eq!(removing(false, true), asks(&[holds, erases]));
    assert_eq!(removing(true, true), asks(&[works, holds, erases]));
    assert_eq!(removing(false, false), asks(&[erases]));
}

#[test]
fn quitting_lists_the_threads_that_work() {
    let mut expected = confirm(
        "Quit Harness?",
        "Stop and quit",
        &["These threads are still working. Quitting stops them."],
    );
    if let Dialog::Confirm { listed, .. } = &mut expected {
        *listed = ["Thread 1", "Thread 2"]
            .map(|title| Listed {
                title: title.to_string(),
                folder: "project".to_string(),
                state: None,
            })
            .to_vec();
    }

    assert_eq!(Asked::Quit(vec![named(1), named(2)]).dialog(3), expected);
}

#[test]
fn discarding_a_draft_says_that_its_text_goes() {
    let expected = confirm("Discard this draft?", "Discard", &["Its text is deleted."]);

    assert_eq!(Asked::DiscardDraft.dialog(3), expected);
}

#[test]
fn a_name_is_asked_for_again_with_what_is_wrong_with_it() {
    let problem = checked_name("  ", "Thread 1").expect_err("no name");

    assert_eq!(
        name_dialog(4, "  ", Some(problem)),
        Dialog::Name {
            number: 4,
            title: "Rename thread".to_string(),
            text: "  ".to_string(),
            confirm: "Rename".to_string(),
            problem: Some("Enter a name.".to_string()),
        }
    );
}

#[test]
fn a_new_name_is_tidied_and_one_left_as_it_was_is_taken_as_it_is() {
    let long = "x".repeat(81);

    assert_eq!(checked_name(" A  new\tname ", "b"), Ok("A new name".into()));
    assert_eq!(
        checked_name(&long, "b"),
        Err("A name has at most 80 characters.")
    );
    assert_eq!(checked_name(&long, &long), Ok(long.clone()));
    assert_eq!(checked_name(" ", " "), Err("Enter a name."));
}
