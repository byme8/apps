use crate::server::manual::{Group, ScenarioInfo};

pub fn to_try(info: &ScenarioInfo) -> Option<&'static str> {
    if info.group != Group::Threads {
        return None;
    }
    match info.name.as_str() {
        "steps" => Some(
            "Try: steer a message into it. Begin the message with late to have it read as the next turn, or with drop to have it left unread.",
        ),
        "commands" => Some("Try: type / in Harness before and after it."),
        "history" => Some("Try: restart Harness, then open the thread again."),
        "gone" | "elsewhere" => Some(
            "Try: restart Harness, open the thread again and send a message. The conversation is sent along.",
        ),
        "look-up" => Some("Try: send a few messages before it, then open its rows."),
        "small-answer" => Some(
            "Try: in a thread longer than 64,000 characters, play gone, restart Harness and send a message. Then open the note below it.",
        ),
        "small-slow" => {
            Some("Try: the same in a long thread, and press Stop while the topics are being found.")
        }
        "small-never" => Some(
            "Try: the same in a long thread. After two minutes the message goes without the topics.",
        ),
        "small-fail" | "small-refuse" | "small-limit" | "small-wrong" => {
            Some("Try: the same in a long thread. The note says why there are no topics.")
        }
        _ => None,
    }
}
