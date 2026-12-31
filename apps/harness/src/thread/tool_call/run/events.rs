use super::{CommandEnd, RunChanges, RunFile, RunItem, RunProgress, RunState, StepEnd, WorkerRun};
use crate::server::event::{FileDiff, Happening, RunEnd, RunEvent, TouchedFile};

const MOST_ITEMS: usize = 500;
const LONGEST_TEXT: usize = 1_000;
const LONGEST_END: usize = 4_000;

fn cut(text: String, longest: usize) -> String {
    let Some((end, _)) = text.char_indices().nth(longest) else {
        return text;
    };
    let left = text[end..].chars().count();
    format!("{} [{left} more characters]", &text[..end])
}

fn short(text: String) -> String {
    cut(text, LONGEST_TEXT)
}

impl From<RunEnd> for RunState {
    fn from(end: RunEnd) -> Self {
        match end {
            RunEnd::Ok => Self::Ok,
            RunEnd::Failed => Self::Failed,
            RunEnd::Stopped => Self::Stopped,
            RunEnd::Refused => Self::Refused,
        }
    }
}

impl From<TouchedFile> for RunFile {
    fn from(file: TouchedFile) -> Self {
        let TouchedFile {
            path,
            what,
            old,
            new,
            withheld,
        } = file;
        let diff = new.map(|new| FileDiff {
            path: path.clone(),
            old,
            new,
        });
        Self {
            path,
            what,
            diff,
            withheld,
        }
    }
}

impl WorkerRun {
    pub(super) fn take(&mut self, RunEvent { at, what }: RunEvent) {
        self.started.get_or_insert(at);
        if self.state == RunState::Asked {
            self.state = RunState::Running;
        }
        match what {
            Happening::StepStart { step, parent, name } => self.push(RunItem::Step {
                number: step,
                parent,
                name: short(name),
                started: at,
                progress: None,
                ended: None,
            }),
            Happening::StepEnd {
                step,
                ok,
                ms,
                error,
            } => {
                if let Some(RunItem::Step { ended, .. }) = self.step(step) {
                    let error = error.map(short);
                    *ended = Some(StepEnd { ok, ms, error });
                }
            }
            Happening::Progress {
                step,
                done: Some(done),
                total: Some(total),
                label,
            } => self.advance(
                step,
                RunProgress {
                    done,
                    total,
                    label: label.map(short),
                },
            ),
            Happening::Log { step, text } => self.push(RunItem::Log {
                parent: step,
                at,
                text: short(text),
            }),
            Happening::CommandStart {
                command,
                parent,
                text,
            } => self.push(RunItem::Command {
                number: command,
                parent,
                text: short(text),
                started: at,
                line: None,
                ended: None,
            }),
            Happening::CommandLine {
                command,
                line: said,
            } => {
                if let Some(RunItem::Command { line, .. }) = self.command(command) {
                    *line = Some(short(said));
                }
            }
            Happening::CommandEnd {
                command,
                code,
                ms,
                characters,
            } => {
                if let Some(RunItem::Command { ended, .. }) = self.command(command) {
                    *ended = Some(CommandEnd {
                        code,
                        ms,
                        characters,
                    });
                }
            }
            Happening::Refused {
                parent,
                what,
                reason,
            } => self.items.push(RunItem::Refusal {
                parent,
                at,
                what: short(what),
                reason: short(reason),
            }),
            Happening::Changed {
                files,
                left_out,
                problem,
            } => {
                self.changes = Some(RunChanges {
                    files: files.into_iter().map(Into::into).collect(),
                    left_out,
                    problem: problem.map(short),
                });
            }
            Happening::End {
                state,
                ms,
                result,
                error,
            } => {
                self.state = state.into();
                self.ms = Some(ms);
                self.result = result.map(|text| cut(text, LONGEST_END));
                self.error = error.map(|text| cut(text, LONGEST_END));
            }
            Happening::Progress { .. } | Happening::Unknown => {}
        }
    }

    fn advance(&mut self, step: u32, now: RunProgress) {
        if step == 0 {
            self.progress = Some(now);
        } else if let Some(RunItem::Step { progress, .. }) = self.step(step) {
            *progress = Some(now);
        }
    }

    fn push(&mut self, item: RunItem) {
        if self.items.len() >= MOST_ITEMS {
            self.left_out += 1;
            let Some(oldest) = self.items.iter().position(RunItem::can_go) else {
                return;
            };
            self.items.remove(oldest);
        }
        self.items.push(item);
    }

    fn step(&mut self, wanted: u32) -> Option<&mut RunItem> {
        let is_it =
            |item: &&mut RunItem| matches!(item, RunItem::Step { number, .. } if *number == wanted);
        self.items.iter_mut().rev().find(is_it)
    }

    fn command(&mut self, wanted: u32) -> Option<&mut RunItem> {
        let is_it = |item: &&mut RunItem| matches!(item, RunItem::Command { number, .. } if *number == wanted);
        self.items.iter_mut().rev().find(is_it)
    }
}
