use std::collections::VecDeque;
use std::ops::Range;
use std::time::{Duration, Instant};

pub const MAX_STEPS: usize = 100;
pub const TYPING_PAUSE: Duration = Duration::from_millis(1000);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub text: String,
    pub selection: Range<usize>,
    pub reversed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditKind {
    Typing,
    DeleteBack,
    DeleteForward,
    Other,
}

#[derive(Clone, Debug)]
struct TypingRun {
    kind: EditKind,
    caret: usize,
    at: Instant,
    last_was_space: bool,
}

#[derive(Default)]
pub struct History {
    undo: VecDeque<Snapshot>,
    redo: Vec<Snapshot>,
    run: Option<TypingRun>,
}

impl History {
    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
        self.run = None;
    }

    pub fn can_undo(&self, current: &str) -> bool {
        self.undo.iter().any(|step| step.text != current)
    }

    pub fn can_redo(&self, current: &str) -> bool {
        self.redo.iter().any(|step| step.text != current)
    }

    pub fn break_run(&mut self) {
        self.run = None;
    }

    pub fn record(
        &mut self,
        before: Snapshot,
        kind: EditKind,
        inserted: &str,
        caret_after: usize,
        now: Instant,
    ) {
        self.redo.clear();
        let starts_with_space = inserted.chars().next().is_some_and(char::is_whitespace);
        let ends_with_space = inserted
            .chars()
            .next_back()
            .is_some_and(char::is_whitespace);
        if kind != EditKind::Other {
            let typing = kind == EditKind::Typing;
            let joins = self.run.as_ref().is_some_and(|run| {
                run.kind == kind
                    && before.selection == (run.caret..run.caret)
                    && now.duration_since(run.at) < TYPING_PAUSE
                    && !(typing && starts_with_space && !run.last_was_space)
            });
            self.run = Some(TypingRun {
                kind,
                caret: caret_after,
                at: now,
                last_was_space: ends_with_space,
            });
            if joins {
                return;
            }
        } else {
            self.run = None;
        }
        self.undo.push_back(before);
        while self.undo.len() > MAX_STEPS {
            self.undo.pop_front();
        }
    }

    pub fn undo(&mut self, current: Snapshot) -> Option<Snapshot> {
        self.run = None;
        while let Some(step) = self.undo.pop_back() {
            if step.text == current.text {
                continue;
            }
            self.redo.push(current);
            return Some(step);
        }
        None
    }

    pub fn redo(&mut self, current: Snapshot) -> Option<Snapshot> {
        self.run = None;
        while let Some(step) = self.redo.pop() {
            if step.text == current.text {
                continue;
            }
            self.undo.push_back(current);
            return Some(step);
        }
        None
    }
}
