use crate::harness::{Harness, HarnessState};
use crate::link::beside::settings::Program;
use crate::server::ServerState;
use crate::server::runtime::{self, Survey};

const NOT_ON_PATH: &str = "It was not found on your PATH.";
const STOPPED: &str = "The agent server has stopped.";
const NEITHER: &str = "Bun or Node";

pub fn server(state: &ServerState, survey: &Survey) -> Program {
    let chosen = survey.chosen();
    let (state, sentence, command) = match state {
        ServerState::RuntimeMissing => (
            "Runtime missing",
            Some(survey.shortfall()),
            Some(runtime::INSTALL_COMMAND.to_string()),
        ),
        ServerState::Starting => ("Starting", None, None),
        ServerState::Running => ("Running", None, None),
        ServerState::Failed(reason) if reason.is_empty() => {
            ("Failed", Some(STOPPED.to_string()), None)
        }
        ServerState::Failed(reason) => ("Failed", Some(reason.clone()), None),
    };
    let paths = match chosen {
        Some(runtime) => vec![runtime.path.display().to_string()],
        None => {
            let found = survey.found.iter();
            found.map(|r| r.path.display().to_string()).collect()
        }
    };
    Program {
        id: "server".to_string(),
        name: chosen.map_or(NEITHER, |runtime| runtime.name).to_string(),
        version: chosen.and_then(|runtime| runtime.version.clone()),
        state: state.to_string(),
        is_trouble: sentence.is_some(),
        paths,
        sentence,
        command,
    }
}

pub fn agent(harness: &Harness) -> Program {
    let (state, version, path, sentence) = match &harness.state {
        HarnessState::Ready { path, version } => ("Ready", Some(version), Some(path), None),
        HarnessState::Missing => ("CLI missing", None, None, Some(NOT_ON_PATH.to_string())),
        HarnessState::TooOld { path, version } => (
            "CLI too old",
            Some(version),
            Some(path),
            Some(format!(
                "Version {version} is installed, {} or newer is needed.",
                harness.min_version
            )),
        ),
        HarnessState::Unusable { path, reason } => (
            "CLI not working",
            None,
            Some(path),
            Some(format!(
                "It did not report its version: {}.",
                reason.trim_end_matches('.')
            )),
        ),
    };
    let is_trouble = sentence.is_some();
    Program {
        id: harness.id.clone(),
        name: harness.name.clone(),
        version: version.cloned(),
        state: state.to_string(),
        is_trouble,
        paths: path.map(|p| p.display().to_string()).into_iter().collect(),
        sentence,
        command: is_trouble.then(|| harness.install_command.clone()),
    }
}
