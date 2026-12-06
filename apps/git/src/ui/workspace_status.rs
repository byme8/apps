use std::path::PathBuf;

use gpui::{AnyElement, AppContext, Context, Rgba, div, prelude::*, px};
use ui_kit_gpui::table::CELL_PAD_X;
use ui_kit_gpui::theme::palette;
use ui_kit_gpui::widgets::tip;

use super::shell::Shell;
use crate::git::workspace_status::{self, RepoStatus};

const STAT_GAP: f32 = 6.0;

fn plural(n: u64, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {many}")
    }
}

fn stat(id: &'static str, text: String, tooltip: String, color: Rgba) -> Option<AnyElement> {
    (!text.is_empty()).then(|| {
        div()
            .id(id)
            .flex_none()
            .text_color(color)
            .tooltip(tip(tooltip))
            .child(text)
            .into_any_element()
    })
}

pub fn stats_column(stats: Vec<AnyElement>) -> Option<AnyElement> {
    (!stats.is_empty()).then(|| {
        div()
            .flex_none()
            .h_full()
            .flex()
            .items_center()
            .gap(px(STAT_GAP))
            .px(px(CELL_PAD_X))
            .children(stats)
            .into_any_element()
    })
}

fn sync_text(s: &RepoStatus) -> (String, String) {
    let Some(up) = &s.upstream else {
        return (String::new(), "No upstream".into());
    };
    if s.upstream_gone {
        return (
            "gone".into(),
            format!("Tracks {up}, which no longer exists"),
        );
    }
    let mut text = Vec::new();
    let mut tip = Vec::new();
    if s.ahead > 0 {
        text.push(format!("↑{}", s.ahead));
        tip.push(format!(
            "{} to push",
            plural(s.ahead.into(), "commit", "commits")
        ));
    }
    if s.behind > 0 {
        text.push(format!("↓{}", s.behind));
        tip.push(format!(
            "{} to pull",
            plural(s.behind.into(), "commit", "commits")
        ));
    }
    if tip.is_empty() {
        return (String::new(), format!("Up to date with {up}"));
    }
    (text.join(" "), format!("{} ({up})", tip.join(", ")))
}

pub fn status_stats(s: &RepoStatus) -> (String, Vec<AnyElement>) {
    let branch = s.branch.clone().unwrap_or_else(|| "detached".into());
    let p = palette();
    let changes = match s.changes {
        0 => String::new(),
        n => format!("~{n}"),
    };
    let tip = plural(s.changes as u64, "changed file", "changed files");
    let changes = stat("changes", changes, tip, p.text);
    let lines = |id, n: u64, sign: &str, what: &str, color| {
        let text = match n {
            0 => String::new(),
            n => format!("{sign}{n}"),
        };
        stat(
            id,
            text,
            format!("{} {what}", plural(n, "line", "lines")),
            color,
        )
    };
    let added = lines("added", s.added, "+", "added", p.success);
    let removed = lines("removed", s.removed, "−", "removed", p.danger_text);
    let (sync, tip) = sync_text(s);
    let sync = stat("sync", sync, tip, p.text_dim);
    let stats = [changes, added, removed, sync]
        .into_iter()
        .flatten()
        .collect();
    (branch, stats)
}

impl Shell {
    pub fn load_workspace_status(&mut self, cx: &mut Context<Self>) {
        let Some(ws) = self.workspace.as_mut() else {
            return;
        };
        ws.status_gen += 1;
        let generation = ws.status_gen;
        let root = ws.root.clone();
        let paths: Vec<PathBuf> = ws
            .repos
            .iter()
            .filter(|r| r.opens())
            .map(|r| r.path.clone())
            .collect();
        let task = cx.background_spawn(async move { workspace_status::read_all(&paths) });
        cx.spawn(async move |this, cx| {
            let found = task.await;
            let _ = this.update(cx, |shell, cx| {
                if let Some(ws) = shell.workspace.as_mut()
                    && ws.status_gen == generation
                    && ws.root == root
                {
                    ws.status = found.into_iter().collect();
                    cx.notify();
                }
            });
        })
        .detach();
    }
}
