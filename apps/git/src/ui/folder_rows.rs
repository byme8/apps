use std::path::{Path, PathBuf};

use gpui::{
    AnyElement, ClickEvent, Context, Div, Rgba, SharedString, Stateful, div, prelude::*, px,
};
use ui_kit_gpui::columns::ROW_HEIGHT;
use ui_kit_gpui::spinner::spinner;
use ui_kit_gpui::status_cell::{FileStatus, StatusCell};
use ui_kit_gpui::table::{CELL_PAD_X, tag_pill};
use ui_kit_gpui::theme::{self, palette, space, text};
use ui_kit_gpui::widgets::{row_action, tip};

use super::changes::LeftMode;
use super::shell::Shell;
use crate::git::batch::{BatchKind, RepoResult};
use crate::git::workspace_status::{RepoStatus, StatusFile};

pub const FILE_INDENT: f32 = 26.0;
pub const SECTION_HEIGHT: f32 = 26.0;

pub fn base_row(id: impl Into<SharedString>, height: f32, indent: f32) -> Stateful<Div> {
    let p = palette();
    div()
        .id(gpui::ElementId::Name(id.into()))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(space::ITEM_X))
        .h(px(height))
        .pl(px(space::ROW_INSET_X + CELL_PAD_X + indent))
        .pr(px(space::ROW_INSET_X + CELL_PAD_X))
        .whitespace_nowrap()
        .cursor_pointer()
        .hover(move |s| s.bg(p.control_hover))
}

pub fn group_title(label: String, color: Rgba) -> Div {
    div()
        .flex()
        .items_center()
        .h(px(SECTION_HEIGHT))
        .mt(px(space::ITEM_X / 2.0))
        .px(px(space::ROW_INSET_X + CELL_PAD_X))
        .text_size(px(text::SMALL))
        .font_weight(theme::MEDIUM)
        .text_color(color)
        .child(label)
}

fn split_path(path: &str) -> (String, String) {
    match path.rsplit_once('/') {
        Some((dir, name)) => (name.to_string(), dir.to_string()),
        None => (path.to_string(), String::new()),
    }
}

impl Shell {
    pub fn batch_mark(&self, path: &Path, _: &mut Context<Self>) -> Option<AnyElement> {
        let p = palette();
        if self.repo_running(path) {
            let now = self.ops.started.elapsed().as_secs_f64();
            return Some(spinner(now, text::BODY, p.text_dim).into_any_element());
        }
        let result = self.repo_result(path)?;
        let (color, text) = match result {
            RepoResult::Done(t) => (p.text_dim, t.clone()),
            RepoResult::Skipped(t) => (p.text_dim, format!("skipped: {t}")),
            RepoResult::Failed(_) => (p.danger_text, "failed".to_string()),
        };
        let id = format!("mark-{}", path.display());
        Some(
            div()
                .id(gpui::ElementId::Name(id.into()))
                .flex_none()
                .text_size(px(text::SMALL))
                .text_color(color)
                .tooltip(tip(result.text().to_string()))
                .child(text)
                .into_any_element(),
        )
    }

    pub fn summary_file_row(
        &self,
        repo: &Path,
        i: usize,
        f: &StatusFile,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let status = FileStatus::from_letter(f.letter).unwrap_or(FileStatus::Modified);
        let (name, dir) = split_path(&f.path);
        let target = (repo.to_path_buf(), f.path.clone());
        base_row(
            format!("file-{}-{i}", repo.display()),
            ROW_HEIGHT,
            FILE_INDENT,
        )
        .tooltip(tip(format!("{}: open it in Changes", f.path)))
        .child(StatusCell::new(status, name).dir(dir))
        .on_click(cx.listener(move |shell, _: &ClickEvent, window, cx| {
            let (repo, file) = target.clone();
            shell.enter_repo(repo, Some(LeftMode::Changes), Some(file), window, cx);
        }))
        .into_any_element()
    }

    pub fn more_row(&self, repo: &Path, more: usize, cx: &mut Context<Self>) -> AnyElement {
        let p = palette();
        let target = repo.to_path_buf();
        base_row(format!("more-{}", repo.display()), ROW_HEIGHT, FILE_INDENT)
            .text_color(p.text_dim)
            .child(format!("… {more} more"))
            .on_click(cx.listener(move |shell, _: &ClickEvent, window, cx| {
                shell.enter_repo(target.clone(), Some(LeftMode::Changes), None, window, cx);
            }))
            .into_any_element()
    }

    pub fn push_button(
        &self,
        repo: &Path,
        s: &RepoStatus,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !s.tracks() || s.ahead == 0 || s.diverged() {
            return None;
        }
        let label = format!("Push ↑{}", s.ahead);
        let target: PathBuf = repo.to_path_buf();
        let tip_text = format!(
            "Push {} to {}",
            s.branch.clone().unwrap_or_default(),
            s.upstream.clone().unwrap_or_default()
        );
        Some(
            row_action(
                gpui::ElementId::Name(format!("push-{}", repo.display()).into()),
                label,
                !self.busy(),
            )
            .tooltip(tip(tip_text))
            .on_click(cx.listener(move |shell, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                shell.run_batch(BatchKind::Push, Some(target.clone()), cx);
            }))
            .into_any_element(),
        )
    }

    pub fn repo_heading(&self, label: &str, branch: Option<String>, stats: Vec<AnyElement>) -> Div {
        let p = palette();
        div()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap(px(space::ITEM_X / 2.0))
            .child(
                div()
                    .flex_none()
                    .font_weight(theme::MEDIUM)
                    .text_color(p.text_strong)
                    .child(label.to_string()),
            )
            .children(branch.map(tag_pill))
            .child(div().flex().items_center().gap(px(6.0)).children(stats))
    }
}
