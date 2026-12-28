#[cfg(test)]
mod tests;

use crate::harness::{Harness, NEW_FOLDER, NotReady};
use crate::link::standing::{Help, Piece, Trouble};
use crate::server::event::Failure;
use crate::server::runtime;
use crate::thread::state::Problem;

const STDERR_LINES: usize = 8;

fn words(text: impl Into<String>) -> Piece {
    Piece {
        text: text.into(),
        is_code: false,
    }
}

fn code(text: impl Into<String>) -> Piece {
    Piece {
        text: text.into(),
        is_code: true,
    }
}

fn told(title: Vec<Piece>, detail: Vec<Piece>) -> Trouble {
    let said = |mut pieces: Vec<Piece>| {
        pieces.retain(|piece| !piece.text.is_empty());
        pieces
    };
    Trouble {
        title: said(title),
        detail: said(detail),
        stderr: String::new(),
        helps: Vec::new(),
    }
}

fn failed(title: String, failure: &Failure) -> Trouble {
    let lines: Vec<&str> = failure.stderr.lines().collect();
    let shown = lines.len().saturating_sub(STDERR_LINES);
    Trouble {
        stderr: lines[shown..].join("\n"),
        ..told(vec![words(title)], vec![words(&failure.message)])
    }
}

fn install(before: String, command: &str) -> Vec<Piece> {
    let after = format!(" in a terminal, then press Retry. {NEW_FOLDER}");
    vec![words(before), code(command), words(after)]
}

fn not_ready(reason: &NotReady, name: &str, harness: Option<&Harness>) -> Trouble {
    let command = harness.map_or("", |harness| &harness.install_command);
    let (title, detail) = match reason {
        NotReady::RuntimeMissing(survey) => (
            "Bun or Node is needed.".to_string(),
            install(
                format!("{} Run ", survey.shortfall()),
                runtime::INSTALL_COMMAND,
            ),
        ),
        NotReady::CliMissing => (
            format!("{name} is not installed."),
            install("It was not found on your PATH. Run ".to_string(), command),
        ),
        NotReady::CliUnusable { program, reason } => (
            format!("{name} did not report its version."),
            vec![
                code(format!("{} --version", program.display())),
                words(format!(": {reason}")),
            ],
        ),
        NotReady::CliTooOld { found } => {
            let needed = harness.map_or("", |harness| &harness.min_version);
            let before = format!("Version {found} is installed, {needed} or newer is needed. Run ");
            (format!("{name} is too old."), install(before, command))
        }
    };
    Trouble {
        helps: vec![Help::Settings],
        ..told(vec![words(title)], detail)
    }
}

pub fn trouble(problem: &Problem, name: &str, harness: Option<&Harness>) -> Trouble {
    match problem {
        Problem::NotReady(reason) => not_ready(reason, name, harness),
        Problem::SignIn(detail) => {
            let command = harness.map_or("", |harness| &harness.sign_in_command);
            let title = vec![
                words(format!("{name} is not signed in. Run ")),
                code(command),
                words(" in a terminal, then press Retry."),
            ];
            told(title, vec![words(detail)])
        }
        Problem::Folder(detail) => Trouble {
            helps: vec![Help::Remove],
            ..told(vec![words("The folder is missing.")], vec![words(detail)])
        },
        Problem::Agent(failure) => failed(format!("{name} reported an error."), failure),
        Problem::Disconnected(failure) => {
            failed("The connection to the agent server ended.".into(), failure)
        }
    }
}

pub fn unreadable(error: &str) -> Trouble {
    let title = format!("This conversation cannot be read: {error}");
    told(vec![words(title)], Vec::new())
}
