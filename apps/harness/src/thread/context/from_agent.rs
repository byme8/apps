use super::task;
use super::text::{TAGS, harmless};
use crate::harness::names::Names;
use crate::thread::message::Message;

const HOW_TO_TAKE_IT: &str = "An agent wrote it, not the user. Work on it here, where the user can follow. That agent does not see your answer; to answer it or to report a result, call send_message with thread";
const OF_MAIN: &str = "An agent wrote it, not the user. Work on it here, where the user can follow and reads your answer. That thread takes no messages, so do not write back to it.";
const ABOUT_REPORT: &str = "The run went on after your call of run_worker and has ended. Harness sends you its report, not the user, and only this once.";
const ABOUT_WORK: &str = "This went on after your turn and has ended. Harness tells you, not the user, and only this once. Go on with what depended on it, or say in a few words what came of it.";

pub fn framed(message: &Message, names: &Names) -> String {
    let Some(sender) = &message.from else {
        return message.text.clone();
    };
    let number = sender.thread.0;
    let title = harmless(names.sender(sender).to_string(), &TAGS);
    let text = harmless(message.text.clone(), &TAGS);
    if sender.is_work() {
        return format!("<background_work>\n{ABOUT_WORK}\n\n{text}\n</background_work>");
    }
    if sender.is_run() {
        return format!("<worker_report>\n{title}. {ABOUT_REPORT}\n\n{text}\n</worker_report>");
    }
    if let Some(how) = message.how {
        return task::framed(how, number, &title, &text);
    }
    let how_to_take_it = if names.is_main(sender.thread) {
        OF_MAIN.to_string()
    } else {
        format!("{HOW_TO_TAKE_IT} {number}.")
    };
    format!(
        "<agent_message>\nThis message is from the agent of thread {number}, \u{201C}{title}\u{201D}, in Harness. {how_to_take_it}\n\n{text}\n</agent_message>"
    )
}
