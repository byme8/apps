use crate::thread::Thread;
use crate::thread::state::State;

fn waiting(thread: &Thread) -> Option<String> {
    let agent = thread.agent();
    if !thread.permissions().is_empty() {
        Some(format!("{agent} is waiting for your permission"))
    } else if !thread.questions().is_empty() {
        Some(format!("{agent} has a question for you"))
    } else {
        None
    }
}

fn state(thread: &Thread) -> Option<String> {
    let agent = thread.agent();
    Some(match thread.state() {
        State::Idle if thread.is_held() => format!("Preparing the conversation for {agent}"),
        State::Idle if thread.works_behind() => format!("{agent} is working in the background"),
        State::Closed | State::Idle | State::Loading | State::Working | State::Waiting => {
            return None;
        }
        State::Failed(_) => "Press Retry to go on.".to_string(),
    })
}

pub fn activity(thread: &Thread) -> Option<String> {
    let agent = thread.agent();
    match thread.state() {
        _ if waiting(thread).is_some() => None,
        State::Loading => Some(format!("Starting {agent}")),
        State::Working | State::Waiting => Some(format!("{agent} is working")),
        State::Closed | State::Idle | State::Failed(_) => None,
    }
}

pub fn status(thread: &Thread) -> Option<String> {
    let problem = || thread.options().problem().map(str::to_string);
    waiting(thread).or_else(problem).or_else(|| state(thread))
}
