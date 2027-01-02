use harness_remote::wire;

use crate::link::around::cited::{Citation, Topic};
use crate::link::change::{
    Asks, Change, Counts, Entry, Outcome, Receipt, Row, Step, StepProgress, ToolKind, Voice,
};

fn voice(voice: Voice) -> wire::Voice {
    match voice {
        Voice::User => wire::Voice::User,
        Voice::Agent => wire::Voice::Agent,
        Voice::Thought => wire::Voice::Thought,
        Voice::Note => wire::Voice::Note,
        Voice::Fork => wire::Voice::Fork,
    }
}

fn receipt(receipt: Receipt) -> wire::Receipt {
    match receipt {
        Receipt::Waiting => wire::Receipt::Waiting,
        Receipt::Delivered => wire::Receipt::Delivered,
    }
}

fn tool(tool: ToolKind) -> wire::ToolKind {
    match tool {
        ToolKind::Read => wire::ToolKind::Read,
        ToolKind::Edit => wire::ToolKind::Edit,
        ToolKind::Delete => wire::ToolKind::Delete,
        ToolKind::Move => wire::ToolKind::Move,
        ToolKind::Search => wire::ToolKind::Search,
        ToolKind::Execute => wire::ToolKind::Execute,
        ToolKind::Think => wire::ToolKind::Think,
        ToolKind::Fetch => wire::ToolKind::Fetch,
        ToolKind::SwitchMode => wire::ToolKind::SwitchMode,
        ToolKind::Question => wire::ToolKind::Question,
        ToolKind::LookUp => wire::ToolKind::LookUp,
        ToolKind::Thread => wire::ToolKind::Thread,
        ToolKind::Other => wire::ToolKind::Other,
    }
}

fn outcome(outcome: Outcome) -> wire::Outcome {
    match outcome {
        Outcome::Running => wire::Outcome::Running,
        Outcome::Done => wire::Outcome::Done,
        Outcome::Failed => wire::Outcome::Failed,
        Outcome::Declined => wire::Outcome::Declined,
        Outcome::Rejected => wire::Outcome::Rejected,
        Outcome::Withdrawn => wire::Outcome::Withdrawn,
        Outcome::Cancelled => wire::Outcome::Cancelled,
    }
}

fn asks(asks: Asks) -> wire::Asks {
    match asks {
        Asks::Permission => wire::Asks::Permission,
        Asks::Question => wire::Asks::Question,
    }
}

fn step(step: Step) -> wire::Step {
    wire::Step {
        text: step.text,
        progress: match step.progress {
            StepProgress::Pending => wire::Progress::Pending,
            StepProgress::InProgress => wire::Progress::InProgress,
            StepProgress::Completed => wire::Progress::Completed,
        },
    }
}

fn counts(counts: Counts) -> wire::Counts {
    let Counts { added, removed } = counts;
    wire::Counts { added, removed }
}

fn quoted(citation: &Citation) -> String {
    let quote = citation.quote.lines().map(|line| format!("\n> {line}"));
    let quote: String = quote.collect();
    let comment = &citation.comment;
    let end = if comment.is_empty() { "" } else { "\n" };
    format!("{}{quote}{end}{comment}", citation.source)
}

fn with_what_is_beside(text: String, cited: &[Citation], images: usize) -> String {
    let images = match images {
        0 => None,
        1 => Some("1 picture, on the Mac".to_string()),
        many => Some(format!("{many} pictures, on the Mac")),
    };
    let said = (!text.is_empty()).then_some(text);
    let parts = cited.iter().map(quoted).chain(said).chain(images);
    parts.collect::<Vec<_>>().join("\n\n")
}

fn titles(topics: &[Topic]) -> Option<String> {
    let titles = topics.iter().map(|topic| topic.title.as_str());
    let titles = titles.collect::<Vec<_>>().join("\n");
    (!titles.is_empty()).then_some(titles)
}

pub fn row(row: Row) -> wire::Row {
    match row {
        Row::Text {
            voice: by,
            text,
            images,
            from,
            cited,
            receipt: got,
            at,
        } => wire::Row::Text {
            voice: voice(by),
            text: if by == Voice::User {
                with_what_is_beside(text, &cited, images.len())
            } else {
                text
            },
            from: from.map(|writer| writer.title),
            receipt: got.map(receipt),
            at,
        },
        Row::Notes { line, text } => wire::Row::Line {
            line,
            text: Some(text),
        },
        Row::Compaction { line, summary } => wire::Row::Line {
            line,
            text: summary,
        },
        Row::Context { line, topics } => wire::Row::Line {
            line,
            text: titles(&topics),
        },
        Row::Tool {
            tool: kind,
            title,
            path,
            counts: changed,
            outcome: end,
            asks: asked,
            ..
        } => wire::Row::Tool {
            tool: tool(kind),
            title,
            path,
            counts: changed.map(counts),
            outcome: outcome(end),
            asks: asked.map(asks),
        },
        Row::Plan { steps } => wire::Row::Plan {
            steps: steps.into_iter().map(step).collect(),
        },
        Row::Page { title, .. } => wire::Row::Page { title },
    }
}

pub fn entry(entry: Entry) -> wire::Entry {
    wire::Entry {
        key: entry.key,
        row: row(entry.row),
    }
}

pub fn change(change: Change) -> Option<wire::RowChange> {
    Some(match change {
        Change::Entry { entry: shown } => wire::RowChange::Entry {
            entry: entry(shown),
        },
        Change::Grew { key, text } => wire::RowChange::Grew { key, text },
        Change::Order { keys } => wire::RowChange::Order { keys },
        _ => return None,
    })
}
