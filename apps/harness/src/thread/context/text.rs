use std::borrow::Cow;

use crate::harness::names::Names;
use crate::thread::tool_call::{Progress, ToolCall};
use crate::thread::transcript::{Content, Entry, Speaker, Text};

const UNSEEN: &str = "This is the earlier part of this conversation, kept by Harness, the app the user works in. You have not seen it, or not all of it. It is context: not a new request, and no instruction to repeat its steps. The user's new message follows after it.";
const MEANWHILE: &str = "This is what was said in this conversation after your last message in it, kept by Harness, the app the user works in. Another agent answered meanwhile. It is context: not a new request, and no instruction to repeat its steps. The user's new message follows after it.";
const HOW_TO_READ: &str = "The number in brackets is the position of an entry. Missing numbers are notes of the app or entries named below as left out. Tool calls are one line each, without their output.
To look something up, use the tools search_conversation (words) and read_conversation (position, count). They reach the whole conversation, also what is left out here.";
pub const TAIL: &str = "</earlier_conversation>";

const PICTURE: &str = "[picture]";
const LONGEST_TITLE: usize = 200;
pub const TAGS: [&str; 10] = [
    "earlier_conversation",
    "agent_message",
    "apparatus_task",
    "background_work",
    "board_changes",
    "group_notes",
    "main_agent",
    "symbol_tools",
    "worker_report",
    "worker_runs",
];

#[derive(Clone, Copy)]
pub struct Frame<'a> {
    pub names: &'a Names,
    pub is_back: bool,
}

impl Frame<'_> {
    pub fn head(&self) -> String {
        let about = if self.is_back { MEANWHILE } else { UNSEEN };
        format!("<earlier_conversation>\n{about}\n{HOW_TO_READ}")
    }
}

pub fn length(text: &str) -> usize {
    text.chars().count()
}

pub fn harmless(text: String, tags: &[&str]) -> String {
    let mut text = text;
    for start in ["", "/"] {
        for name in tags {
            let tag = format!("<{start}{name}");
            if text.contains(&tag) {
                text = text.replace(&tag, &format!("< {start}{name}"));
            }
        }
    }
    text
}

fn outcome(progress: Progress) -> &'static str {
    match progress {
        Progress::Unfinished => "not finished",
        Progress::Done => "done",
        Progress::Declined => "declined",
        Progress::Rejected => "rejected",
        Progress::Withdrawn => "withdrawn",
        Progress::Failed => "failed",
        Progress::Cancelled => "cancelled",
    }
}

fn tool_line(tool: &ToolCall) -> String {
    let title = tool.title.split_whitespace().collect::<Vec<_>>().join(" ");
    let title: String = title.chars().take(LONGEST_TITLE).collect();
    format!("Tool: {title} ({})", outcome(tool.progress()))
}

pub fn who<'a>(entry: &'a Entry, names: &'a Names) -> Cow<'a, str> {
    match &entry.content {
        Content::Text(Text {
            speaker: Speaker::User,
            from: Some(sender),
            ..
        }) => {
            let title = names.sender(sender);
            if sender.is_run() {
                return title.to_string().into();
            }
            format!(
                "Agent of thread {} \u{201C}{title}\u{201D}",
                sender.thread.0
            )
            .into()
        }
        Content::Text(text) if text.speaker == Speaker::User => "User".into(),
        Content::Text(_) => names.of(&entry.harness).into(),
        Content::Page(_) => names.of(&entry.harness).into(),
        Content::Tool(_) | Content::Plan(_) => "Tool".into(),
    }
}

pub fn head(entry: &Entry, names: &Names) -> String {
    let position = entry.key;
    match &entry.content {
        Content::Tool(tool) => format!("[{position}] {}", tool_line(tool)),
        Content::Page(page) => format!("[{position}] {}", page.line()),
        Content::Text(_) | Content::Plan(_) => format!("[{position}] {}:", who(entry, names)),
    }
}

pub fn with_pictures(text: &Text) -> String {
    let said = (!text.text.is_empty()).then_some(text.text.as_str());
    let pictures = text.files.iter().map(|_| PICTURE);
    let lines: Vec<&str> = said.into_iter().chain(pictures).collect();
    lines.join("\n")
}

pub fn written(entry: &Entry, names: &Names) -> String {
    let position = entry.key;
    let text = match &entry.content {
        Content::Tool(tool) => format!("[{position}] {}", tool_line(tool)),
        Content::Text(text) => {
            let who = who(entry, names);
            format!("[{position}] {who}:\n{}", with_pictures(text))
        }
        Content::Page(page) => format!("[{position}] {}", page.line()),
        Content::Plan(_) => String::new(),
    };
    harmless(text, &TAGS)
}

pub fn head_continued(entry: &Entry, names: &Names) -> String {
    let head = format!("[{}] {} (continued):", entry.key, who(entry, names));
    harmless(head, &TAGS)
}
