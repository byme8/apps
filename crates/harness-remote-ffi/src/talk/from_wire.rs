use harness_remote::wire::{
    Asked, Asks, Entry, Outcome, Phase, Progress, Receipt, Row, Standing, ToolKind, Voice,
};

use super::rows::{
    TalkAsked, TalkAsks, TalkEntry, TalkOutcome, TalkPhase, TalkProgress, TalkReceipt, TalkRow,
    TalkStanding, TalkStep, TalkTool, TalkVoice,
};

fn voice(voice: Voice) -> Option<TalkVoice> {
    Some(match voice {
        Voice::User => TalkVoice::User,
        Voice::Agent => TalkVoice::Agent,
        Voice::Thought => TalkVoice::Thought,
        Voice::Note => TalkVoice::Note,
        Voice::Fork => TalkVoice::Fork,
        Voice::Unknown => return None,
    })
}

fn receipt(receipt: Receipt) -> Option<TalkReceipt> {
    match receipt {
        Receipt::Waiting => Some(TalkReceipt::Waiting),
        Receipt::Delivered => Some(TalkReceipt::Delivered),
        Receipt::Unknown => None,
    }
}

fn tool(tool: ToolKind) -> TalkTool {
    match tool {
        ToolKind::Read => TalkTool::Read,
        ToolKind::Edit => TalkTool::Edit,
        ToolKind::Delete => TalkTool::Delete,
        ToolKind::Move => TalkTool::Move,
        ToolKind::Search => TalkTool::Search,
        ToolKind::Execute => TalkTool::Execute,
        ToolKind::Think => TalkTool::Think,
        ToolKind::Fetch => TalkTool::Fetch,
        ToolKind::SwitchMode => TalkTool::SwitchMode,
        ToolKind::Question => TalkTool::Question,
        ToolKind::LookUp => TalkTool::LookUp,
        ToolKind::Thread => TalkTool::Thread,
        ToolKind::Other => TalkTool::Other,
    }
}

fn outcome(outcome: Outcome) -> TalkOutcome {
    match outcome {
        Outcome::Running => TalkOutcome::Running,
        Outcome::Done => TalkOutcome::Done,
        Outcome::Failed => TalkOutcome::Failed,
        Outcome::Declined => TalkOutcome::Declined,
        Outcome::Rejected => TalkOutcome::Rejected,
        Outcome::Withdrawn => TalkOutcome::Withdrawn,
        Outcome::Cancelled => TalkOutcome::Cancelled,
        Outcome::Unknown => TalkOutcome::Unknown,
    }
}

fn asks(asks: Asks) -> TalkAsks {
    match asks {
        Asks::Permission => TalkAsks::Permission,
        Asks::Question | Asks::Unknown => TalkAsks::Question,
    }
}

fn progress(progress: Progress) -> TalkProgress {
    match progress {
        Progress::InProgress => TalkProgress::InProgress,
        Progress::Completed => TalkProgress::Completed,
        Progress::Pending | Progress::Unknown => TalkProgress::Pending,
    }
}

fn row(row: &Row) -> TalkRow {
    match row.clone() {
        Row::Text {
            voice: by,
            text,
            from,
            receipt: got,
            at,
        } => voice(by).map_or(TalkRow::Unknown, |voice| TalkRow::Said {
            voice,
            text,
            from,
            receipt: got.and_then(receipt),
            at,
        }),
        Row::Line { line, text } => TalkRow::Line { line, text },
        Row::Tool {
            tool: kind,
            title,
            path,
            counts,
            outcome: end,
            asks: asked,
        } => TalkRow::Tool {
            tool: tool(kind),
            title,
            path,
            added: counts.map_or(0, |counts| counts.added),
            removed: counts.map_or(0, |counts| counts.removed),
            outcome: outcome(end),
            asks: asked.map(asks),
        },
        Row::Plan { steps } => TalkRow::Plan {
            steps: steps
                .into_iter()
                .map(|step| TalkStep {
                    text: step.text,
                    progress: progress(step.progress),
                })
                .collect(),
        },
        Row::Page { title } => TalkRow::Page { title },
        Row::Unknown => TalkRow::Unknown,
    }
}

impl From<&Entry> for TalkEntry {
    fn from(entry: &Entry) -> Self {
        Self {
            key: entry.key,
            row: row(&entry.row),
        }
    }
}

fn asked(asked: &Asked) -> TalkAsked {
    TalkAsked {
        opening: asked.opening,
        number: asked.number,
        title: asked.title.clone(),
        text: asked.text.clone(),
    }
}

impl From<&Standing> for TalkStanding {
    fn from(standing: &Standing) -> Self {
        Self {
            phase: match standing.phase {
                Phase::Loading => TalkPhase::Loading,
                Phase::Ready | Phase::Unknown => TalkPhase::Ready,
                Phase::Working => TalkPhase::Working,
                Phase::Stopped => TalkPhase::Stopped,
            },
            in_turn: standing.in_turn,
            status: standing.status.clone(),
            activity: standing.activity.clone(),
            trouble: standing.trouble.clone(),
            requests: standing.requests.iter().map(asked).collect(),
        }
    }
}
