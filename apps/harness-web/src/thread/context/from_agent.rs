use super::text::harmless;
use crate::harness::names::Names;
use crate::thread::message::Message;

const TAGS: [&str; 2] = ["agent_message", "earlier_conversation"];
const HOW_TO_TAKE_IT: &str = "An agent wrote it, not the user. Work on it here, where the user can follow. That agent does not see your answer; to answer it or to report a result, call send_message with thread";

pub fn framed(message: &Message, names: &Names) -> String {
    let Some(sender) = &message.from else {
        return message.text.clone();
    };
    let number = sender.thread.0;
    let title = harmless(names.sender(sender).to_string(), &TAGS);
    let text = harmless(message.text.clone(), &TAGS);
    format!(
        "<agent_message>\nThis message is from the agent of thread {number}, \u{201C}{title}\u{201D}, in Harness. {HOW_TO_TAKE_IT} {number}.\n\n{text}\n</agent_message>"
    )
}
