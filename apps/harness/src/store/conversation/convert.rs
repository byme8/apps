use rust_database::Result;

use super::content::{
    StoredDelivery, StoredDiff, StoredInput, StoredProgress, StoredSender, StoredSpeaker,
    StoredStep, StoredStepProgress, StoredToolBody, StoredToolContent, StoredToolKind,
};
use crate::server::event::{FileDiff, PlanStep, StepProgress, ToolContent, ToolInput, ToolKind};
use crate::thread::ThreadId;
use crate::thread::message::Sender;
use crate::thread::tool_call::{Progress, ToolCall};
use crate::thread::transcript::{Delivery, Speaker};

macro_rules! mirrored {
    ($one:ident, $other:ident, $($variant:ident),*) => {
        impl From<$one> for $other {
            fn from(one: $one) -> Self {
                match one {
                    $($one::$variant => Self::$variant,)*
                }
            }
        }

        impl From<$other> for $one {
            fn from(other: $other) -> Self {
                match other {
                    $($other::$variant => Self::$variant,)*
                }
            }
        }
    };
}

macro_rules! mirrored_text {
    ($one:ident, $other:ident, $($variant:ident),*) => {
        impl From<$one> for $other {
            fn from(one: $one) -> Self {
                match one {
                    $($one::$variant(value) => Self::$variant(value.into()),)*
                }
            }
        }

        impl From<$other> for $one {
            fn from(other: $other) -> Self {
                match other {
                    $($other::$variant(value) => Self::$variant(value.into()),)*
                }
            }
        }
    };
}

mirrored!(Delivery, StoredDelivery, Waiting, Steered, Delivered);
mirrored!(
    StepProgress,
    StoredStepProgress,
    Pending,
    InProgress,
    Completed
);
mirrored!(
    Progress,
    StoredProgress,
    Unfinished,
    Done,
    Declined,
    Rejected,
    Withdrawn,
    Failed,
    Cancelled
);
mirrored!(
    ToolKind,
    StoredToolKind,
    Read,
    Edit,
    Delete,
    Move,
    Search,
    Execute,
    Think,
    Fetch,
    SwitchMode,
    Question,
    LookUp,
    Thread,
    Other
);
mirrored_text!(ToolInput, StoredInput, Command, Fields);
mirrored_text!(ToolContent, StoredToolContent, Text, Diff, Other);

impl From<Sender> for StoredSender {
    fn from(Sender { thread, title }: Sender) -> Self {
        Self {
            thread: thread.0,
            title,
        }
    }
}

impl From<StoredSender> for Sender {
    fn from(StoredSender { thread, title }: StoredSender) -> Self {
        Self {
            thread: ThreadId(thread),
            title,
        }
    }
}

impl From<FileDiff> for StoredDiff {
    fn from(FileDiff { path, old, new }: FileDiff) -> Self {
        Self { path, old, new }
    }
}

impl From<StoredDiff> for FileDiff {
    fn from(StoredDiff { path, old, new }: StoredDiff) -> Self {
        Self { path, old, new }
    }
}

impl From<PlanStep> for StoredStep {
    fn from(PlanStep { text, progress }: PlanStep) -> Self {
        Self {
            text,
            progress: progress.into(),
        }
    }
}

impl From<StoredStep> for PlanStep {
    fn from(StoredStep { text, progress }: StoredStep) -> Self {
        Self {
            text,
            progress: progress.into(),
        }
    }
}

impl From<StoredSpeaker> for Speaker {
    fn from(speaker: StoredSpeaker) -> Self {
        match speaker {
            StoredSpeaker::Agent => Self::Agent,
            StoredSpeaker::Thought => Self::Thought,
            StoredSpeaker::Note => Self::Note,
            StoredSpeaker::Break => Self::Break,
            StoredSpeaker::Context => Self::Context,
            StoredSpeaker::Notes => Self::Notes,
            StoredSpeaker::Fork => Self::Fork,
            StoredSpeaker::Compaction => Self::Compaction,
        }
    }
}

pub(super) fn stored_speaker(speaker: Speaker) -> Result<StoredSpeaker> {
    match speaker {
        Speaker::Agent => Ok(StoredSpeaker::Agent),
        Speaker::Thought => Ok(StoredSpeaker::Thought),
        Speaker::Note => Ok(StoredSpeaker::Note),
        Speaker::Break => Ok(StoredSpeaker::Break),
        Speaker::Context => Ok(StoredSpeaker::Context),
        Speaker::Notes => Ok(StoredSpeaker::Notes),
        Speaker::Fork => Ok(StoredSpeaker::Fork),
        Speaker::Compaction => Ok(StoredSpeaker::Compaction),
        Speaker::User => Err("a message of the user does not grow".into()),
    }
}

pub fn into_each<A, B: From<A>>(values: Vec<A>) -> Vec<B> {
    values.into_iter().map(B::from).collect()
}

impl From<&ToolCall> for StoredToolBody {
    fn from(tool: &ToolCall) -> Self {
        Self {
            content: into_each(tool.content.clone()),
            paths: tool.paths.clone(),
            input: into_each(tool.input.clone()),
        }
    }
}
