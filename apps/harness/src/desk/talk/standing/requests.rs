#[cfg(test)]
mod tests;

use crate::link::standing::{Ask, Offer, Offered, Question, Request};
use crate::server::event::{self, ToolKind};
use crate::thread::Thread;
use crate::thread::ending::line_of;
use crate::thread::permission::Asked;
use crate::thread::question::{Asking, Pick, Picked};
use crate::thread::tool_call::ToolCall;
use crate::thread::transcript::Content;
use crate::thread::transcript::Entry;

const ALLOW_THIS: &str = "Allow this?";

fn question_about(tool: &ToolCall) -> &'static str {
    match tool.kind {
        ToolKind::Read => "Allow reading this?",
        ToolKind::Edit if tool.creates_file() => "Allow creating this file?",
        ToolKind::Edit => "Allow this change?",
        ToolKind::Delete => "Allow deleting this?",
        ToolKind::Move => "Allow moving this?",
        ToolKind::Search | ToolKind::LookUp => "Allow this search?",
        ToolKind::Execute if tool.run.is_some() => "Allow running this script?",
        ToolKind::Execute => "Allow running this command?",
        ToolKind::Fetch => "Allow fetching this?",
        ToolKind::SwitchMode => "Allow switching to another mode?",
        ToolKind::Think | ToolKind::Question | ToolKind::Thread | ToolKind::Other => ALLOW_THIS,
    }
}

fn title_of(tool: &ToolCall) -> String {
    let says_more = !tool.title.trim().is_empty() && tool.command() != Some(tool.title.as_str());
    let title = says_more.then(|| tool.title.clone());
    title.unwrap_or_default()
}

fn permission(asked: &Asked, tool: Option<&ToolCall>) -> Ask {
    let choices = asked.choices.iter().map(|choice| Offered {
        id: choice.id.clone(),
        name: choice.name.clone(),
        allows: choice.allows,
    });
    Ask::Permission {
        question: tool.map_or(ALLOW_THIS, question_about).to_string(),
        choices: choices.collect(),
    }
}

fn question((question, picked): (&event::Question, &Picked)) -> Question {
    let options = question.choices.iter().map(|choice| Offer {
        label: choice.label.clone(),
        description: choice.description.clone(),
        preview: choice.preview.clone(),
    });
    let offered = 0..question.choices.len();
    let is_picked = |at: &usize| picked.has(Pick::Choice(*at));
    Question {
        header: question.header.clone(),
        text: question.text.clone(),
        is_multiple: question.multiple,
        options: options.collect(),
        picked: offered.filter(is_picked).map(|at| at as u32).collect(),
        is_other: picked.has(Pick::Other),
        typed: picked.typed().to_string(),
    }
}

fn questions(asking: &Asking) -> Ask {
    Ask::Questions {
        questions: asking.each().map(question).collect(),
        is_ready: asking.answers().is_some(),
    }
}

fn entry_of<'a>(thread: &'a Thread, tool: &str) -> (Option<&'a Entry>, Option<&'a ToolCall>) {
    let transcript = thread.transcript();
    let entry = transcript.tool_at(tool).map(|at| &transcript.entries()[at]);
    let tool = entry.and_then(|entry| match &entry.content {
        Content::Tool(tool) => Some(tool),
        _ => None,
    });
    (entry, tool)
}

pub fn permission_asked(thread: &Thread) -> Option<String> {
    let asked = thread.permissions().all().first()?;
    let (_, tool) = entry_of(thread, &asked.tool);
    let title = tool.map(|tool| line_of(&tool.title));
    let title = title.filter(|title| !title.is_empty());
    Some(title.unwrap_or_else(|| tool.map_or(ALLOW_THIS, question_about).to_string()))
}

pub fn question_asked(thread: &Thread) -> Option<String> {
    let asking = thread.questions().all().first()?;
    let first = asking.each().next();
    Some(first.map_or_else(String::new, |(question, _)| line_of(&question.text)))
}

fn request(
    thread: &Thread,
    (id, tool): (u64, &str),
    ask: impl FnOnce(Option<&ToolCall>) -> Ask,
) -> Request {
    let (entry, tool) = entry_of(thread, tool);
    Request {
        id,
        entry: entry.map(|entry| entry.key),
        title: tool.map(title_of).unwrap_or_default(),
        ask: ask(tool),
    }
}

pub fn requests(thread: &Thread) -> Vec<Request> {
    let permissions = thread.permissions().all().iter().map(|asked| {
        request(thread, (asked.id, &asked.tool), |tool| {
            permission(asked, tool)
        })
    });
    let asked = thread.questions().all().iter();
    let asked =
        asked.map(|asking| request(thread, (asking.id, &asking.tool), |_| questions(asking)));
    let mut requests: Vec<Request> = permissions.chain(asked).collect();
    requests.sort_by_key(|request| request.id);
    requests
}
