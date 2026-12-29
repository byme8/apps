mod live;
#[cfg(test)]
mod tests;

use std::sync::LazyLock;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

const BETWEEN_CHECKS_MS: u64 = 5 * 60 * 1000;
const AFTER_RESET_MS: u64 = 2000;
const RETRIES: u8 = 3;
const BETWEEN_CHECKS_SECONDS: &str = "HARNESS_LIMITS_SECONDS";

static BETWEEN_CHECKS: LazyLock<u64> = LazyLock::new(|| {
    let chosen = std::env::var(BETWEEN_CHECKS_SECONDS).ok();
    let seconds: Option<u64> = chosen.and_then(|seconds| seconds.trim().parse().ok());
    seconds.map_or(BETWEEN_CHECKS_MS, |seconds| seconds * 1000)
});

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum WindowKind {
    Session,
    Weekly,
    Monthly,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LimitWindow {
    pub id: String,
    pub kind: WindowKind,
    pub label: String,
    pub used: u8,
    pub resets_at: Option<u64>,
    pub minutes: Option<u32>,
    pub model: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Limits {
    Windows {
        plan: Option<String>,
        windows: Vec<LimitWindow>,
    },
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum LimitsProblem {
    SignIn,
    Failed,
}

#[derive(Clone, Debug)]
pub struct Reading {
    pub limits: Limits,
    pub at: u64,
}

#[derive(Debug, Default)]
pub struct Known {
    pub reading: Option<Reading>,
    pub is_checking: bool,
    pub problem: Option<LimitsProblem>,
    last_try: Option<u64>,
    is_owed: bool,
    pays_owed: bool,
    retries_left: u8,
    resets_seen: u64,
    changed: Vec<LimitWindow>,
}

pub fn now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| since.as_millis() as u64)
}

impl Known {
    pub fn is_due(&self, now: u64) -> bool {
        self.last_try
            .is_none_or(|last| now < last || now - last >= *BETWEEN_CHECKS)
    }

    #[cfg(test)]
    pub fn tried_before(&mut self, ms: u64) {
        self.last_try = Some(now() - ms);
    }

    pub fn owes(&mut self) {
        self.is_owed = true;
        self.retries_left = RETRIES;
    }

    pub fn owes_at_once(&mut self) {
        self.owes();
        self.last_try = None;
    }

    fn resets(&self) -> impl Iterator<Item = u64> {
        let windows = match self.reading.as_ref().map(|reading| &reading.limits) {
            Some(Limits::Windows { windows, .. }) => windows.as_slice(),
            Some(Limits::None) | None => &[],
        };
        let resets = windows.iter().filter_map(|window| window.resets_at);
        resets.filter(|reset| *reset > self.resets_seen)
    }

    pub fn wants_check(&mut self, now: u64) -> bool {
        let has_reset = self.resets().any(|reset| reset + AFTER_RESET_MS <= now);
        if has_reset {
            self.owes();
        }
        self.is_owed && !self.is_checking && self.is_due(now)
    }

    pub fn looks_again_in(&self, now: u64) -> Option<u64> {
        if self.is_checking {
            return None;
        }
        let next = if self.is_owed {
            self.last_try.map(|last| last + *BETWEEN_CHECKS)
        } else {
            self.resets().min().map(|reset| reset + AFTER_RESET_MS)
        };
        next.map(|next| next.saturating_sub(now))
    }

    pub fn begins(&mut self, now: u64) {
        self.is_checking = true;
        self.pays_owed = std::mem::take(&mut self.is_owed);
        self.resets_seen = now.saturating_sub(AFTER_RESET_MS);
        self.changed.clear();
    }

    pub fn is_cut_off(&mut self) {
        self.is_owed |= self.is_checking;
        self.is_checking = false;
        self.changed.clear();
    }

    fn owes_again(&mut self, was_due: bool) {
        if self.pays_owed && !self.is_owed && self.retries_left > 0 {
            self.is_owed = true;
            self.retries_left -= u8::from(was_due);
        }
    }

    pub fn ends(&mut self, outcome: Result<Limits, LimitsProblem>, now: u64) {
        let was_due = self.is_due(now);
        self.is_checking = false;
        self.last_try = Some(now);
        let changed = std::mem::take(&mut self.changed);
        match outcome {
            Ok(mut limits) => {
                limits.follow(changed);
                self.problem = None;
                self.reading = Some(Reading { limits, at: now });
            }
            Err(problem) => {
                self.problem = Some(problem);
                if problem == LimitsProblem::Failed {
                    self.owes_again(was_due);
                }
            }
        }
    }
}
