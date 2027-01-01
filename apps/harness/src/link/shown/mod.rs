pub mod cited;
pub mod images;
pub mod notes;
pub mod opens;
mod worker;

use super::around::cited::Citation;
use super::around::together::Writer;
use super::change::{
    Asks, Counts, Outcome, Receipt, Row, Step, StepProgress, ToolKind, Voice, WorkerRun,
};
use super::compose::message_box::KeptImage;
use crate::pages::pictures::Pictures;
use crate::server::event;
use crate::thread::Thread;
use crate::thread::tool_call::{Progress, ToolCall};
use crate::thread::transcript::{Content, Delivery, Entry, Speaker, Text};

pub fn beside_text(text: &Text, entry: &Entry, from: (&Thread, &Pictures)) -> Beside {
    let (thread, pictures) = from;
    let beside = Beside {
        at: entry.at,
        images: images::images(&text.files, pictures),
        from: notes::writer(text, thread),
        in_place: notes::notes(text)
            .or_else(|| notes::compaction(text))
            .or_else(|| cited::context(entry, thread)),
        ..Beside::default()
    };
    cited::with_citations(text, beside)
}

#[derive(Default)]
pub struct Beside {
    pub at: Option<u64>,
    pub address: Option<String>,
    pub asks: Option<Asks>,
    pub path: Option<String>,
    pub file: Option<String>,
    pub counts: Option<Counts>,
    pub thread: Option<u64>,
    pub opens: Option<String>,
    pub images: Vec<KeptImage>,
    pub from: Option<Writer>,
    pub cited: Vec<Citation>,
    pub in_place: Option<Row>,
    pub run: Option<Box<WorkerRun>>,
}

fn voice(speaker: Speaker) -> Voice {
    match speaker {
        Speaker::User => Voice::User,
        Speaker::Agent => Voice::Agent,
        Speaker::Thought => Voice::Thought,
        Speaker::Note
        | Speaker::Context
        | Speaker::Notes
        | Speaker::Break
        | Speaker::Compaction => Voice::Note,
        Speaker::Fork => Voice::Fork,
    }
}

fn receipt(text: &Text) -> Option<Receipt> {
    let is_delivered = text.is_read || text.delivery == Delivery::Delivered;
    text.is_steered.then_some(if is_delivered {
        Receipt::Delivered
    } else {
        Receipt::Waiting
    })
}

fn outcome(tool: &ToolCall) -> Outcome {
    match tool.progress() {
        Progress::Unfinished => Outcome::Running,
        Progress::Done => Outcome::Done,
        Progress::Failed => Outcome::Failed,
        Progress::Declined => Outcome::Declined,
        Progress::Rejected => Outcome::Rejected,
        Progress::Withdrawn => Outcome::Withdrawn,
        Progress::Cancelled => Outcome::Cancelled,
    }
}

pub fn kind(kind: event::ToolKind) -> ToolKind {
    match kind {
        event::ToolKind::Read => ToolKind::Read,
        event::ToolKind::Edit => ToolKind::Edit,
        event::ToolKind::Delete => ToolKind::Delete,
        event::ToolKind::Move => ToolKind::Move,
        event::ToolKind::Search => ToolKind::Search,
        event::ToolKind::Execute => ToolKind::Execute,
        event::ToolKind::Think => ToolKind::Think,
        event::ToolKind::Fetch => ToolKind::Fetch,
        event::ToolKind::SwitchMode => ToolKind::SwitchMode,
        event::ToolKind::Question => ToolKind::Question,
        event::ToolKind::LookUp => ToolKind::LookUp,
        event::ToolKind::Thread => ToolKind::Thread,
        event::ToolKind::Other => ToolKind::Other,
    }
}

fn step(step: &event::PlanStep) -> Step {
    Step {
        text: step.text.clone(),
        progress: match step.progress {
            event::StepProgress::Pending => StepProgress::Pending,
            event::StepProgress::InProgress => StepProgress::InProgress,
            event::StepProgress::Completed => StepProgress::Completed,
        },
    }
}

pub fn row(content: &Content, beside: Beside) -> Row {
    if let Some(row) = beside.in_place {
        return row;
    }
    match content {
        Content::Text(text) => Row::Text {
            voice: voice(text.speaker),
            text: text.text.clone(),
            images: beside.images,
            from: beside.from,
            cited: beside.cited,
            receipt: receipt(text),
            at: beside.at,
        },
        Content::Tool(tool) => Row::Tool {
            tool: kind(tool.kind),
            title: tool.title.replace('\n', " "),
            path: beside.path,
            file: beside.file,
            counts: beside.counts,
            outcome: outcome(tool),
            asks: beside.asks,
            thread: beside.thread,
            opens: beside.opens,
            images: beside.images,
            run: beside.run,
        },
        Content::Plan(steps) => Row::Plan {
            steps: steps.iter().map(step).collect(),
        },
        Content::Page(page) => Row::Page {
            title: page.title.clone(),
            height: page.height,
            address: beside.address,
            source: page.source.as_ref().map(|path| path.display().to_string()),
        },
    }
}
