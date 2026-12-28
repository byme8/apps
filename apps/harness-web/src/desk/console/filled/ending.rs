use crate::link::beside::console::Ending;
use crate::server::event::{FailureKind, SessionFailure, StopReason};
use crate::server::manual::Act;

pub fn ends_turn_only(how: Ending) -> bool {
    !matches!(how, Ending::Crash | Ending::ServerExit)
}

fn stop(reason: StopReason) -> Act {
    Act::End { reason }
}

fn fail(kind: FailureKind, message: &str) -> SessionFailure {
    SessionFailure {
        kind,
        message: message.to_string(),
        detail: String::new(),
        session_ended: false,
    }
}

pub fn end(how: Ending) -> Act {
    let failure = match how {
        Ending::EndTurn => return stop(StopReason::EndTurn),
        Ending::TokenLimit => return stop(StopReason::MaxTokens),
        Ending::TooManyTurns => return stop(StopReason::MaxTurnRequests),
        Ending::Refusal => return stop(StopReason::Refusal),
        Ending::ServerExit => return Act::Exit {},
        Ending::SignIn => fail(
            FailureKind::SignIn,
            "The login has expired. The fake agent only pretends this; Retry is enough.",
        ),
        Ending::AgentError => fail(
            FailureKind::Agent,
            "API Error: 529 The service is overloaded. Try again in a few minutes.",
        ),
        Ending::Crash => SessionFailure {
            detail: "fatal: the heap is out of memory\n    at read (agent/files.js:118:21)"
                .to_string(),
            session_ended: true,
            ..fail(
                FailureKind::Agent,
                "The process has ended with the code 134.",
            )
        },
    };
    Act::Fail { failure }
}
