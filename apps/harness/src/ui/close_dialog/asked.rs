use gpui::{Rgba, SharedString};
use ui_kit_gpui::theme::palette;

const SETTLED_KEPT: &str = "Settled threads are kept behind \u{201C}Settled\u{201D}.";
const SETTLED_KEPT_BUT_WORKING: &str =
    "Settled threads are kept behind \u{201C}Settled\u{201D}. Working ones stay here.";
const ERASES_ONE: &str = "Its conversation is erased for good.";
const ERASES_SEVERAL: &str = "What is removed is erased for good.";

#[derive(Clone, Debug)]
pub struct Named {
    pub title: SharedString,
    pub folder: SharedString,
}

impl Named {
    fn line(&self) -> String {
        format!("{} — {}", self.title, self.folder)
    }
}

pub struct Below {
    pub thread: Named,
    pub working: bool,
    pub unsent: bool,
    pub settled: bool,
}

impl Below {
    fn is_costly(&self) -> bool {
        self.working || self.unsent
    }

    fn state(&self) -> String {
        let working = self.working.then_some("working");
        let unsent = self.unsent.then_some("unsent text");
        let settled = self.settled.then_some("settled");
        let states = [working, unsent, settled].into_iter().flatten();
        states.collect::<Vec<_>>().join(", ")
    }
}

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
    pub(super) fn fill(&self) -> Rgba {
        match self {
            Asked::SettleTree { .. } => palette().primary,
            _ => palette().danger,
        }
    }

    pub(super) fn title(&self) -> &'static str {
        match self {
            Asked::Quit(_) => "Quit Harness?",
            Asked::Remove { .. } | Asked::RemoveTree { .. } => "Remove this thread?",
            Asked::SettleTree { .. } => "Settle this thread?",
            Asked::DiscardDraft => "Discard this draft?",
            Asked::DeleteGroup { .. } => "Delete this group?",
        }
    }

    pub(super) fn confirm(&self) -> SharedString {
        match self {
            Asked::Quit(_) => "Stop and quit".into(),
            Asked::Remove { .. } => "Remove".into(),
            Asked::RemoveTree { below, .. } => match below.len() + 1 {
                2 => "Remove both".into(),
                all => format!("Remove all {all}").into(),
            },
            Asked::SettleTree { below, .. } => {
                let resting = below.iter().filter(|below| !below.working).count();
                match resting + 1 {
                    2 if below.len() == 1 => "Settle both".into(),
                    count if resting == below.len() => format!("Settle all {count}").into(),
                    count => format!("Settle {count}").into(),
                }
            }
            Asked::DiscardDraft => "Discard".into(),
            Asked::DeleteGroup { .. } => "Delete".into(),
        }
    }

    pub(super) fn only_this(&self) -> Option<&'static str> {
        match self {
            Asked::RemoveTree { .. } => Some("Remove only this one"),
            Asked::SettleTree { .. } => Some("Settle only this one"),
            _ => None,
        }
    }

    pub(super) fn about(&self) -> Option<String> {
        match self {
            Asked::Remove { thread, .. }
            | Asked::RemoveTree { thread, .. }
            | Asked::SettleTree { thread, .. } => Some(thread.line()),
            Asked::DeleteGroup { name, .. } => Some(name.clone()),
            Asked::Quit(_) | Asked::DiscardDraft => None,
        }
    }

    pub(super) fn listed(&self) -> Option<Vec<(String, String)>> {
        match self {
            Asked::Quit(threads) => {
                let rows = threads.iter().map(|thread| (thread.line(), String::new()));
                Some(rows.collect())
            }
            Asked::RemoveTree { below, .. } | Asked::SettleTree { below, .. } => {
                let row = |below: &Below| (below.thread.line(), below.state());
                Some(below.iter().map(row).collect())
            }
            Asked::Remove { .. } | Asked::DiscardDraft | Asked::DeleteGroup { .. } => None,
        }
    }

    pub(super) fn sentences(&self) -> Vec<String> {
        match self {
            Asked::Quit(_) => {
                vec!["These threads are still working. Quitting stops them.".into()]
            }
            Asked::DiscardDraft => vec!["Its text is deleted.".into()],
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

    pub(super) fn spelled(&self) -> String {
        let rows = self.listed().unwrap_or_default().into_iter();
        let rows = rows.map(|(line, state)| match state.as_str() {
            "" => line,
            state => format!("{line}, {state}"),
        });
        let parts = std::iter::once(self.title().to_string()).chain(self.sentences());
        let parts = parts.chain(self.about()).chain(rows);
        parts.collect::<Vec<_>>().join("\n")
    }
}
