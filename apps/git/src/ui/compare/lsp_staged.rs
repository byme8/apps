use std::path::Path;

use gpui::Context;
use ui_kit_gpui::diff_view::Side;

use super::diff_load::Source;
use super::diff_pane::FileDiffPane;
use crate::git::content::{FileContent, is_binary};

fn same_as_disk(path: &Path, shown: &[String]) -> bool {
    let Ok(bytes) = std::fs::read(path) else {
        return false;
    };
    let content = FileContent {
        binary: is_binary(&bytes),
        bytes,
    };
    let Some(text) = content.text() else {
        return false;
    };
    let disk: Vec<&str> = text.lines().collect();
    let shown: Vec<&str> = shown.iter().map(|l| l.trim_end_matches('\r')).collect();
    trimmed(&disk) == trimmed(&shown)
}

fn trimmed<'a>(lines: &'a [&'a str]) -> &'a [&'a str] {
    let end = lines
        .iter()
        .rposition(|l| !l.is_empty())
        .map_or(0, |i| i + 1);
    &lines[..end]
}

impl FileDiffPane {
    pub(super) fn lsp_check_staged(&mut self, cx: &mut Context<Self>) {
        self.lsp.staged_differs = false;
        let Some(Source::Index(rel)) = self.shown_sources.as_ref().map(|s| s.new.clone()) else {
            return;
        };
        let path = self.repo.join(&rel);
        let shown = self.view.read(cx).side_lines(Side::New).to_vec();
        let generation = self.generation;
        let check = cx.background_executor().spawn({
            let path = path.clone();
            async move { same_as_disk(&path, &shown) }
        });
        self.lsp.staged_check = Some(cx.spawn(async move |this, cx| {
            let same = check.await;
            let _ = this.update(cx, |this, cx| {
                if this.generation != generation {
                    return;
                }
                if same {
                    this.lsp.text = Some((Side::New, path));
                    this.lsp_sync(cx);
                } else {
                    this.lsp.staged_differs = true;
                }
            });
        }));
    }
}
