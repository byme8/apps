use crate::link::threads::{Dialog, Listed};

pub use super::named::{Below, Named};
use super::naming::Naming;
pub use super::naming::checked_name;

const ERASES_ONE: &str = "Its conversation is erased for good.";
const ERASES_SEVERAL: &str = "What is removed is erased for good.";
const SETTLED_KEPT: &str = "Settled threads are kept behind \u{201C}Settled\u{201D}.";
const SETTLED_KEPT_BUT_WORKING: &str =
    "Settled threads are kept behind \u{201C}Settled\u{201D}. Working ones stay here.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    Quit(Vec<Named>),
    Remove {
        thread: Named,
        working: bool,
        unsent: bool,
    },
    RemoveTree {
        thread: Named,
        working: bool,
        unsent: bool,
        below: Vec<Below>,
    },
    SettleTree {
        thread: Named,
        below: Vec<Below>,
    },
    DiscardDraft,
    DeleteGroup {
        name: String,
        threads: usize,
    },
}

fn about_group(threads: usize) -> String {
    match threads {
        0 => "Its notes are deleted.".to_string(),
        1 => "Its notes are deleted. Its thread stays and goes back to its folder.".to_string(),
        count => {
            format!("Its notes are deleted. Its {count} threads stay and go back to their folders.")
        }
    }
}

fn lost(thread: &Named, working: bool, unsent: bool) -> impl Iterator<Item = String> {
    let stops = working.then(|| format!("{} is still working. Removing stops it.", thread.title));
    let deletes =
        unsent.then(|| "It holds text you have not sent. The text is deleted.".to_string());
    stops.into_iter().chain(deletes)
}

fn about_below(below: &[Below]) -> impl Iterator<Item = String> {
    let is_one = below.len() == 1;
    let stay = if is_one {
        "1 thread is below it. When you remove only this one, it stays and takes its place."
            .to_string()
    } else {
        let count = below.len();
        format!(
            "{count} threads are below it. When you remove only this one, they stay and take its place."
        )
    };
    let costs = below.iter().any(Below::is_costly).then(|| {
        let costs = if is_one {
            "Removing it too stops it and deletes text that is not sent."
        } else {
            "Removing them too stops those that work and deletes text that is not sent."
        };
        costs.to_string()
    });
    [stay].into_iter().chain(costs)
}

fn about_settling(below: &[Below]) -> Vec<String> {
    let stay = match below.len() {
        1 => "1 thread below it stays if you settle only this one.".to_string(),
        count => format!("{count} threads below it stay if you settle only this one."),
    };
    let kept = if below.iter().any(|below| below.working) {
        SETTLED_KEPT_BUT_WORKING
    } else {
        SETTLED_KEPT
    };
    vec![stay, kept.to_string()]
}

impl Asked {
    fn title(&self) -> &'static str {
        match self {
            Asked::Quit(_) => "Quit Harness?",
            Asked::Remove { .. } | Asked::RemoveTree { .. } => "Remove this thread?",
            Asked::SettleTree { .. } => "Settle this thread?",
            Asked::DiscardDraft => "Discard this draft?",
            Asked::DeleteGroup { .. } => "Delete this group?",
        }
    }

    fn confirm(&self) -> String {
        match self {
            Asked::Quit(_) => "Stop and quit".to_string(),
            Asked::Remove { .. } => "Remove".to_string(),
            Asked::RemoveTree { below, .. } => match below.len() + 1 {
                2 => "Remove both".to_string(),
                all => format!("Remove all {all}"),
            },
            Asked::SettleTree { below, .. } => {
                let resting = below.iter().filter(|below| !below.working).count();
                match resting + 1 {
                    2 if below.len() == 1 => "Settle both".to_string(),
                    count if resting == below.len() => format!("Settle all {count}"),
                    count => format!("Settle {count}"),
                }
            }
            Asked::DiscardDraft => "Discard".to_string(),
            Asked::DeleteGroup { .. } => "Delete".to_string(),
        }
    }

    fn only_this(&self) -> Option<String> {
        match self {
            Asked::RemoveTree { .. } => Some("Remove only this one".to_string()),
            Asked::SettleTree { .. } => Some("Settle only this one".to_string()),
            _ => None,
        }
    }

    fn about(&self) -> Option<String> {
        match self {
            Asked::Remove { thread, .. }
            | Asked::RemoveTree { thread, .. }
            | Asked::SettleTree { thread, .. } => Some(thread.line()),
            Asked::DeleteGroup { name, .. } => Some(name.clone()),
            Asked::Quit(_) | Asked::DiscardDraft => None,
        }
    }

    fn listed(&self) -> Vec<Listed> {
        match self {
            Asked::Quit(threads) => threads.iter().map(Named::listed).collect(),
            Asked::RemoveTree { below, .. } | Asked::SettleTree { below, .. } => {
                below.iter().map(Below::listed).collect()
            }
            Asked::Remove { .. } | Asked::DiscardDraft | Asked::DeleteGroup { .. } => Vec::new(),
        }
    }

    fn sentences(&self) -> Vec<String> {
        match self {
            Asked::Quit(_) => {
                vec!["These threads are still working. Quitting stops them.".to_string()]
            }
            Asked::DiscardDraft => vec!["Its text is deleted.".to_string()],
            Asked::DeleteGroup { threads, .. } => vec![about_group(*threads)],
            Asked::SettleTree { below, .. } => about_settling(below),
            Asked::Remove {
                thread,
                working,
                unsent,
            } => lost(thread, *working, *unsent)
                .chain([ERASES_ONE.to_string()])
                .collect(),
            Asked::RemoveTree {
                thread,
                working,
                unsent,
                below,
            } => lost(thread, *working, *unsent)
                .chain(about_below(below))
                .chain([ERASES_SEVERAL.to_string()])
                .collect(),
        }
    }

    pub fn dialog(&self, number: u32) -> Dialog {
        Dialog::Confirm {
            number,
            title: self.title().to_string(),
            about: self.about(),
            sentences: self.sentences(),
            listed: self.listed(),
            confirm: self.confirm(),
            only_this: self.only_this(),
            is_destructive: !matches!(self, Asked::SettleTree { .. }),
        }
    }
}

pub fn name_dialog(number: u32, text: &str, problem: Option<&str>) -> Dialog {
    Naming::Thread.dialog(number, text, problem.map(str::to_string))
}
