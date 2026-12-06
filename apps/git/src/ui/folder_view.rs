use std::path::PathBuf;

use gpui::{AnyElement, ClickEvent, Context, div, prelude::*, px};
use ui_kit_gpui::columns::{ROW_HEIGHT, empty_note};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::scrollbar::scroll_area;
use ui_kit_gpui::table::CELL_PAD_X;
use ui_kit_gpui::theme::{palette, space};

use super::changes::LeftMode;
use super::compare::BAR_HEIGHT;
use super::folder_rows::{SECTION_HEIGHT, base_row, group_title};
use super::shell::Shell;
use super::workspace_status::status_stats;
use crate::git::batch::RepoResult;
use crate::git::workspace_status::RepoStatus;

const FILES_SHOWN: usize = 8;

struct Item {
    path: PathBuf,
    label: String,
    status: RepoStatus,
}

fn attention(status: &RepoStatus, result: Option<&RepoResult>) -> Option<String> {
    match result {
        Some(RepoResult::Failed(t)) => return Some(t.clone()),
        Some(RepoResult::Skipped(t)) => return Some(t.clone()),
        _ => {}
    }
    if status.branch.is_none() {
        Some("detached HEAD".into())
    } else if status.upstream_gone {
        Some("its upstream branch is gone".into())
    } else if status.diverged() {
        Some(format!(
            "diverged ↑{} ↓{}: open it to rebase or merge",
            status.ahead, status.behind
        ))
    } else {
        None
    }
}

impl Shell {
    fn folder_items(&self) -> Vec<Item> {
        let Some(ws) = self.workspace.as_ref() else {
            return Vec::new();
        };
        ws.repos
            .iter()
            .filter(|r| r.opens())
            .filter_map(|r| {
                let status = ws.status.get(&r.path)?.clone();
                let root = r.path == ws.root;
                let label = if root {
                    format!("{} (root)", r.label)
                } else {
                    r.label.clone()
                };
                Some(Item {
                    path: r.path.clone(),
                    label,
                    status,
                })
            })
            .collect()
    }

    fn repo_line(
        &self,
        item: &Item,
        tab: LeftMode,
        note: Option<String>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = palette();
        let (branch, mut stats) = status_stats(&item.status);
        if let Some(mark) = self.batch_mark(&item.path, cx) {
            stats.insert(0, mark);
        }
        let heading = self.repo_heading(&item.label, Some(branch), stats);
        let note = note.map(|n| div().flex_none().text_color(p.danger_text).child(n));
        let push = self.push_button(&item.path, &item.status, cx);
        let target = item.path.clone();
        base_row(
            format!("repo-line-{}", item.path.display()),
            SECTION_HEIGHT,
            0.0,
        )
        .child(heading)
        .children(note)
        .children(push)
        .on_click(cx.listener(move |shell, _: &ClickEvent, window, cx| {
            shell.enter_repo(target.clone(), Some(tab), None, window, cx);
        }))
        .into_any_element()
    }

    pub fn folder_summary(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = palette();
        let items = self.folder_items();
        let total = self
            .workspace
            .as_ref()
            .map_or(0, |w| w.repos.iter().filter(|r| r.opens()).count());
        let mut rows: Vec<AnyElement> = Vec::new();
        let mut flagged = Vec::new();
        let mut behind = Vec::new();
        let mut ahead = Vec::new();
        let mut clean = Vec::new();
        let changed: Vec<&Item> = items.iter().filter(|i| i.status.changes > 0).collect();
        if !changed.is_empty() {
            rows.push(
                group_title(format!("Changed · {}", changed.len()), p.text_dim).into_any_element(),
            );
        }
        for item in &changed {
            let note = attention(&item.status, self.repo_result(&item.path));
            rows.push(self.repo_line(item, LeftMode::Changes, note, cx));
            let files = &item.status.files;
            for (i, f) in files.iter().take(FILES_SHOWN).enumerate() {
                rows.push(self.summary_file_row(&item.path, i, f, cx));
            }
            if files.len() > FILES_SHOWN {
                rows.push(self.more_row(&item.path, files.len() - FILES_SHOWN, cx));
            }
        }
        for item in items.iter().filter(|i| i.status.changes == 0) {
            match attention(&item.status, self.repo_result(&item.path)) {
                Some(note) => flagged.push((item, note)),
                None if item.status.behind > 0 => behind.push(item),
                None if item.status.ahead > 0 => ahead.push(item),
                None => clean.push(item.label.clone()),
            }
        }
        if !flagged.is_empty() {
            rows.push(
                group_title(
                    format!("Needs attention · {}", flagged.len()),
                    p.danger_text,
                )
                .into_any_element(),
            );
            for (item, note) in flagged {
                rows.push(self.repo_line(item, LeftMode::Branches, Some(note), cx));
            }
        }
        for (title, list) in [("Behind", behind), ("To push", ahead)] {
            if list.is_empty() {
                continue;
            }
            rows.push(
                group_title(format!("{title} · {}", list.len()), p.text_dim).into_any_element(),
            );
            for item in list {
                rows.push(self.repo_line(item, LeftMode::Branches, None, cx));
            }
        }
        if !clean.is_empty() && clean.len() < items.len() {
            rows.push(
                div()
                    .px(px(space::ROW_INSET_X + CELL_PAD_X))
                    .py(px(space::ITEM_X))
                    .text_color(p.text_dim)
                    .child(format!("Clean and up to date: {}", clean.join(", ")))
                    .into_any_element(),
            );
        }
        let body = if items.is_empty() {
            empty_note("Reading the repositories...").into_any_element()
        } else if clean.len() == items.len() {
            empty_note(format!(
                "All {total} repositories are clean and up to date."
            ))
            .into_any_element()
        } else {
            let scroll = self
                .workspace
                .as_ref()
                .map(|w| w.folder.scroll.clone())
                .unwrap_or_default();
            let list = div()
                .id("folder-summary-rows")
                .size_full()
                .flex()
                .flex_col()
                .pb(px(ROW_HEIGHT))
                .overflow_y_scroll()
                .track_scroll(&scroll)
                .children(rows);
            scroll_area("folder-summary", scroll, list).into_any_element()
        };
        let changed_n = changed.len();
        let behind_n = items.iter().filter(|i| i.status.behind > 0).count();
        let ahead_n = items.iter().filter(|i| i.status.ahead > 0).count();
        let totals = format!(
            "{total} repositories · {changed_n} with changes · {behind_n} behind · {ahead_n} to push"
        );
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .h(px(BAR_HEIGHT))
                    .px(px(space::ROW_INSET_X + CELL_PAD_X))
                    .border_b_1()
                    .border_color(p.line)
                    .text_color(p.text_dim)
                    .child(totals),
            )
            .child(body)
            .inspect_as("folder summary")
            .into_any_element()
    }
}
