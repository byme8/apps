use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gpui::{Context, FocusHandle, ListAlignment, ListState, Task, px};

use super::history_rows::{HistoryRow, RowKey};
use super::ops_ui::{OpAction, Outcome};
use super::shell::{LIST_OVERDRAW, Shell};
use crate::git::cmd::GitResult;
use crate::git::history::{History, Op};
use crate::git::history_budget::{self, BUDGET_BYTES, Pool};
use crate::git::history_compare::Outcome as Compared;
use crate::git::history_scan::Scan;
use crate::tabs_state;

const RETRY_FIRST: Duration = Duration::from_secs(1);
const RETRY_MAX: Duration = Duration::from_secs(8);

#[derive(Default)]
pub struct Entry {
    pub history: Option<History>,
    pub error: Option<String>,
    pub running: bool,
    pub(super) pending: Option<Scan>,
    pub(super) op: Option<Op>,
    pub(super) away: bool,
    pub(super) retry: Duration,
    pub later: Option<Task<()>>,
    pub(super) resets: u64,
}

pub struct Histories {
    pub(super) of: HashMap<String, Entry>,
    pub filter: Option<String>,
    pool: Pool,
    next_id: u64,
    pub(super) operations: u64,
    pub open: HashSet<u64>,
    pub rows: Vec<HistoryRow>,
    pub sel: Option<RowKey>,
    pub list: ListState,
    pub focus: FocusHandle,
}

pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

pub fn failed_op(action: &OpAction, outcome: &Outcome) -> Option<Op> {
    use super::changes_ops::ChangeOp;
    let op = match action {
        OpAction::CherryPickAbort => return Some(Op::CherryPickAbort),
        OpAction::Checkout(_) | OpAction::CheckoutRemote(_) | OpAction::CheckoutDetached(_) => {
            Op::Checkout
        }
        OpAction::CherryPick { .. } => Op::CherryPick,
        OpAction::Pull(_) => Op::Pull,
        OpAction::Change(ChangeOp::Commit(_)) => Op::Commit,
        _ => return None,
    };
    matches!(outcome, Outcome::Failed(_) | Outcome::Conflicted(_)).then_some(op)
}

impl Histories {
    pub fn new(cx: &mut Context<Shell>) -> Self {
        Histories {
            of: HashMap::new(),
            filter: None,
            pool: Pool::default(),
            next_id: 1,
            operations: 0,
            open: HashSet::new(),
            rows: Vec::new(),
            sel: None,
            list: ListState::new(0, ListAlignment::Top, px(LIST_OVERDRAW)),
            focus: cx.focus_handle().tab_stop(true),
        }
    }

    pub fn operation_done(&mut self, root: &Path, op: Option<Op>) {
        self.operations += 1;
        let entry = self.of.entry(tabs_state::key(root)).or_default();
        entry.pending = None;
        let restored = |op: &Option<Op>| matches!(op, Some(Op::Restore { .. }));
        if op.is_some() && (restored(&op) || !restored(&entry.op)) {
            entry.op = op;
        }
    }

    pub fn forget(&mut self, root: &Path) {
        let Some(entry) = self.of.get_mut(&tabs_state::key(root)) else {
            return;
        };
        for step in entry.history.iter().flat_map(|h| &h.steps) {
            self.open.remove(&step.id);
        }
        *entry = Entry {
            running: entry.running,
            resets: entry.resets + 1,
            ..Entry::default()
        };
        self.sel = None;
        self.filter = None;
    }

    pub fn leave(&mut self, root: &Path) {
        self.filter = None;
        let entry = self.of.get_mut(&tabs_state::key(root));
        if let Some(e) = entry.filter(|e| e.history.is_some()) {
            e.away = true;
        }
    }

    pub fn of(&self, root: &Path) -> Option<&Entry> {
        self.of.get(&tabs_state::key(root))
    }

    pub(super) fn settle(&mut self, key: &str, time: i64, result: GitResult<Compared>) -> bool {
        let Some(entry) = self.of.get_mut(key) else {
            return false;
        };
        let (mut known, mut draft) = match result {
            Ok(Compared::Settled(known, draft)) => (known, draft),
            Ok(Compared::Unsettled) => {
                entry.retry = (entry.retry * 2).clamp(RETRY_FIRST, RETRY_MAX);
                return false;
            }
            Err(e) => {
                entry.error = Some(e.message);
                return false;
            }
        };
        self.pool.share(&mut known, draft.as_mut());
        entry.retry = Duration::ZERO;
        entry.later = None;
        entry.error = None;
        entry.op = None;
        match &mut entry.history {
            Some(h) => h.known = known.into(),
            None => entry.history = Some(History::new(*known, time)),
        }
        if let (Some(draft), Some(h)) = (draft, &mut entry.history) {
            h.push(self.next_id, time, draft);
            self.next_id += 1;
        }
        let mut all: Vec<&mut History> = self
            .of
            .values_mut()
            .filter_map(|e| e.history.as_mut())
            .collect();
        history_budget::fit(&mut all, BUDGET_BYTES);
        true
    }
}

impl Shell {
    pub fn recording_error(&self) -> Option<String> {
        let entry = self.repo.as_ref().and_then(|r| self.history.of(r));
        let failed = entry.and_then(|e| e.error.clone());
        failed.or_else(|| self.watch.as_ref().and_then(|w| w.error.clone()))
    }

    pub fn open_history(&self) -> Option<&History> {
        self.history.of(self.repo.as_ref()?)?.history.as_ref()
    }
}
