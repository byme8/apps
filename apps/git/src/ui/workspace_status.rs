use std::path::PathBuf;

use gpui::{AppContext, Context};
use ui_kit_gpui::table::Cell;
use ui_kit_gpui::theme::palette;

use super::shell::Shell;
use crate::git::workspace_status::{self, RepoStatus};

const CHANGES_WIDTH: f32 = 52.0;
const SYNC_WIDTH: f32 = 72.0;

fn plural(n: u64, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {many}")
    }
}

fn cell(text: String, width: f32, tooltip: String) -> Cell {
    Cell {
        number: text.into(),
        unit: "".into(),
        color: palette().text,
        width,
        unit_slot: Some(0.0),
        tooltip: Some(tooltip.into()),
    }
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

pub fn status_cells(s: &RepoStatus) -> (String, Vec<Cell>) {
    let branch = s.branch.clone().unwrap_or_else(|| "detached".into());
    let changes = if s.changes == 0 {
        cell(String::new(), CHANGES_WIDTH, "No changes".into())
    } else {
        let tip = plural(s.changes as u64, "changed file", "changed files");
        cell(format!("~{}", s.changes), CHANGES_WIDTH, tip)
    };
    let (sync, tip) = sync_text(s);
    (branch, vec![changes, cell(sync, SYNC_WIDTH, tip)])
}

impl Shell {
    pub fn load_workspace_status(&mut self, cx: &mut Context<Self>) {
        let Some(ws) = self.workspace.as_mut() else {
            return;
        };
        ws.status_gen += 1;
        let generation = ws.status_gen;
        let root = ws.root.clone();
        let paths: Vec<PathBuf> = ws.repos.iter().map(|r| r.path.clone()).collect();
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
