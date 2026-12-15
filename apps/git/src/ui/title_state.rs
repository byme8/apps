use gpui::{Context, DismissEvent, Pixels, Point, Window, prelude::*};
use ui_kit_gpui::menu::{ContextMenu, MenuItem};

use super::format;
use super::ops_ui::OpAction;
use super::shell::Shell;
use crate::git::ops::PullMode;
use crate::git::refs::RefInfo;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sync {
    pub pull: String,
    pub push: String,
    pub pull_tip: String,
    pub push_tip: String,
}

fn plural(n: u32, one: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {one}s")
    }
}

fn counted(label: &str, arrow: char, n: u32) -> String {
    if n == 0 {
        label.into()
    } else {
        format!("{label} {arrow}{n}")
    }
}

impl Shell {
    pub fn head_ref(&self) -> Option<&RefInfo> {
        self.refs.locals.iter().find(|r| r.is_head)
    }

    pub fn head_label(&self) -> String {
        match (&self.head.branch, &self.head.hash) {
            (Some(b), _) => b.clone(),
            (None, Some(h)) => format!("Detached at {}", format::short(h)),
            (None, None) => "No commits yet".into(),
        }
    }

    pub fn changes(&self) -> (String, String) {
        let w = self.work;
        let total = w.total();
        if total == 0 {
            return ("No changes".into(), "The working tree is clean.".into());
        }
        let parts: Vec<String> = [
            (w.staged, "staged"),
            (w.unstaged, "not staged"),
            (w.untracked, "untracked"),
            (w.conflicted, "conflicted"),
        ]
        .into_iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, what)| format!("{n} {what}"))
        .collect();
        (plural(total, "change"), parts.join(", "))
    }

    pub fn sync(&self) -> Sync {
        let upstream = self
            .head_ref()
            .and_then(|r| r.upstream.clone().map(|up| (up, r)));
        let Some((up, r)) = upstream else {
            return Sync {
                pull: "Pull".into(),
                push: "Push".into(),
                pull_tip: "This branch has no upstream to pull from".into(),
                push_tip: "Push this branch and set its upstream".into(),
            };
        };
        if r.upstream_gone {
            return Sync {
                pull: "Pull".into(),
                push: "Push".into(),
                pull_tip: format!("Tracks {up}, which no longer exists"),
                push_tip: format!("Push this branch to {up}, which no longer exists"),
            };
        }
        let pull_tip = match r.behind {
            0 => format!("Fast-forward from {up}; it has nothing new"),
            n => format!("Fast-forward from {up}: {} to pull", plural(n, "commit")),
        };
        let push_tip = match r.ahead {
            0 => format!("Push to {up}; nothing to push"),
            n => format!("Push to {up}: {} to push", plural(n, "commit")),
        };
        Sync {
            pull: counted("Pull", '↓', r.behind),
            push: counted("Push", '↑', r.ahead),
            pull_tip,
            push_tip,
        }
    }

    pub fn pull_enabled(&self) -> bool {
        !self.busy() && self.head_ref().is_some_and(|r| r.upstream.is_some())
    }

    pub fn open_pull_menu(
        &mut self,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let enabled = self.pull_enabled();
        let this = cx.entity().downgrade();
        let items = [
            ("Pull (fast-forward)", PullMode::FastForward),
            ("Pull (rebase)", PullMode::Rebase),
            ("Pull (merge)", PullMode::Merge),
        ]
        .into_iter()
        .map(|(label, mode)| {
            let this = this.clone();
            MenuItem::action(label, enabled, move |_, cx| {
                let _ = this.update(cx, |shell, cx| shell.run_op(OpAction::Pull(mode), cx));
            })
        })
        .collect();
        let anchor = self.chrome.pull_anchor.get();
        let menu = cx.new(|cx| match anchor {
            Some(bounds) => ContextMenu::anchored_to(bounds, items, window, cx),
            None => ContextMenu::new(at, items, window, cx),
        });
        let subscription = cx.subscribe(&menu, |shell, _, _: &DismissEvent, cx| {
            shell.menu = None;
            cx.notify();
        });
        self.menu = Some((menu, subscription));
        cx.notify();
    }
}
