#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum TalkVoice {
    User,
    Agent,
    Thought,
    Note,
    Fork,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum TalkReceipt {
    Waiting,
    Delivered,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum TalkTool {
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
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum TalkOutcome {
    Running,
    Done,
    Failed,
    Declined,
    Rejected,
    Withdrawn,
    Cancelled,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum TalkAsks {
    Permission,
    Question,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum TalkProgress {
    Pending,
    InProgress,
    Completed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum TalkPhase {
    Loading,
    Ready,
    Working,
    Stopped,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct TalkStep {
    pub text: String,
    pub progress: TalkProgress,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum TalkRow {
    Said {
        voice: TalkVoice,
        text: String,
        from: Option<String>,
        receipt: Option<TalkReceipt>,
        at: Option<u64>,
    },
    Line {
        line: String,
        text: Option<String>,
    },
    Tool {
        tool: TalkTool,
        title: String,
        path: Option<String>,
        added: u32,
        removed: u32,
        outcome: TalkOutcome,
        asks: Option<TalkAsks>,
    },
    Plan {
        steps: Vec<TalkStep>,
    },
    Page {
        title: String,
    },
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct TalkEntry {
    pub key: u64,
    pub row: TalkRow,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct TalkAsked {
    pub opening: u64,
    pub number: u64,
    pub title: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct TalkStanding {
    pub phase: TalkPhase,
    pub in_turn: bool,
    pub status: Option<String>,
    pub activity: Option<String>,
    pub trouble: Option<String>,
    pub requests: Vec<TalkAsked>,
}
