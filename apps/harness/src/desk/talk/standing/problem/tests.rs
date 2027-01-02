use std::path::PathBuf;

use super::{trouble, unreadable};
use crate::harness::{Harness, HarnessState, NEW_FOLDER, NotReady};
use crate::link::standing::{Help, Piece, Trouble};
use crate::server::event::Failure;
use crate::server::runtime::Survey;
use crate::thread::state::Problem;

fn harness() -> Harness {
    Harness {
        id: "fake".to_string(),
        name: "Fake agent".to_string(),
        colour: String::new(),
        icon: None,
        install_command: "install-fake".to_string(),
        sign_in_command: "fake login".to_string(),
        min_version: "2.0".to_string(),
        steering: false,
        images: false,
        harness_tools: true,
        forking: true,
        small_room: None,
        modes: Vec::new(),
        state: HarnessState::Missing,
    }
}

fn marked(pieces: &[Piece]) -> String {
    let marked = pieces.iter().map(|piece| match piece.is_code {
        true => format!("`{}`", piece.text),
        false => piece.text.clone(),
    });
    marked.collect()
}

fn told(problem: &Problem) -> (String, String) {
    let Trouble { title, detail, .. } = trouble(problem, "Fake agent", Some(&harness()));
    (marked(&title), marked(&detail))
}

fn is_told(problem: &Problem, title: &str, detail: &str) {
    assert_eq!(told(problem), (title.to_string(), detail.to_string()));
}

#[test]
fn what_is_missing_is_told_with_the_command_that_brings_it() {
    let after = format!("in a terminal, then press Retry. {NEW_FOLDER}");
    is_told(
        &Problem::NotReady(NotReady::CliMissing),
        "Fake agent is not installed.",
        &format!("It was not found on your PATH. Run `install-fake` {after}"),
    );
    let found = "1.4".to_string();
    is_told(
        &Problem::NotReady(NotReady::CliTooOld { found }),
        "Fake agent is too old.",
        &format!("Version 1.4 is installed, 2.0 or newer is needed. Run `install-fake` {after}"),
    );
    let (title, detail) = told(&Problem::NotReady(NotReady::RuntimeMissing(
        Survey::default(),
    )));
    assert_eq!(title, "Bun or Node is needed.");
    assert!(detail.starts_with("Neither ") && detail.contains(" Run `"));
}

#[test]
fn an_agent_that_does_not_answer_is_told_with_what_was_run() {
    let unusable = NotReady::CliUnusable {
        program: PathBuf::from("/bin/fake"),
        reason: "It crashed.".to_string(),
    };
    is_told(
        &Problem::NotReady(unusable),
        "Fake agent did not report its version.",
        "`/bin/fake --version`: It crashed.",
    );
}

#[test]
fn signing_in_is_asked_for_in_the_title() {
    is_told(
        &Problem::SignIn("The token has expired.".to_string()),
        "Fake agent is not signed in. Run `fake login` in a terminal, then press Retry.",
        "The token has expired.",
    );
}

#[test]
fn only_a_missing_folder_offers_to_remove_the_thread() {
    let folder = Problem::Folder("/work is gone.".to_string());
    is_told(&folder, "The folder is missing.", "/work is gone.");
    assert_eq!(trouble(&folder, "", None).helps, [Help::Remove]);
    let sign_in = Problem::SignIn(String::new());
    assert_eq!(trouble(&sign_in, "", None).helps, []);
}

#[test]
fn whatever_is_not_ready_leads_to_the_settings() {
    let unusable = NotReady::CliUnusable {
        program: PathBuf::from("/bin/fake"),
        reason: String::new(),
    };
    let found = "1.4".to_string();
    for reason in [
        NotReady::RuntimeMissing(Survey::default()),
        NotReady::CliMissing,
        NotReady::CliTooOld { found },
        unusable,
    ] {
        let told = trouble(&Problem::NotReady(reason), "Fake agent", Some(&harness()));
        assert_eq!(told.helps, [Help::Settings]);
    }
}

#[test]
fn a_failure_shows_the_last_lines_the_agent_wrote() {
    let lines: Vec<String> = (1..=10).map(|line| line.to_string()).collect();
    let failure = Failure {
        message: String::new(),
        stderr: lines.join("\n"),
    };
    let agent = trouble(&Problem::Agent(failure.clone()), "Fake agent", None);
    assert_eq!(marked(&agent.title), "Fake agent reported an error.");
    assert_eq!(agent.detail, []);
    assert_eq!(agent.stderr, lines[2..].join("\n"));
    let ended = trouble(&Problem::Disconnected(failure), "Fake agent", None);
    let title = "The connection to the agent server ended.";
    assert_eq!(marked(&ended.title), title);
}

#[test]
fn a_conversation_that_cannot_be_read_says_why_in_its_title() {
    let told = unreadable("the disk is full");
    let title = "This conversation cannot be read: the disk is full";
    assert_eq!(
        (marked(&told.title), told.detail),
        (title.to_string(), vec![])
    );
}
