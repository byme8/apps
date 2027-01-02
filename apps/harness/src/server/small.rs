use serde::Serialize;
use serde_json::Value;

use super::event::Event;
use super::wire::WireError;
use crate::thread::ThreadId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SmallPurpose {
    Topics,
    Sorting,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SmallFailure {
    TimeOut,
    Refused,
    Limit,
    SignIn,
    Other(String),
}

impl SmallFailure {
    pub fn of(code: &str, message: String) -> Self {
        match code {
            "timeOut" => Self::TimeOut,
            "refused" => Self::Refused,
            "limit" => Self::Limit,
            "signIn" => Self::SignIn,
            _ => Self::Other(message),
        }
    }
}

pub(super) fn answered(
    purpose: SmallPurpose,
    thread: ThreadId,
    request: u64,
    outcome: Result<Value, WireError>,
) -> Event {
    let outcome = outcome
        .map(|mut result| result.get_mut("answer").map_or(Value::Null, Value::take))
        .map_err(|error| SmallFailure::of(&error.code, error.message));
    match purpose {
        SmallPurpose::Topics => Event::SmallAnswered {
            thread,
            request,
            outcome,
        },
        SmallPurpose::Sorting => Event::Sorted {
            thread,
            request,
            outcome,
        },
    }
}
