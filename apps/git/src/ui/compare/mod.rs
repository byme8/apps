mod commit_rows;
mod commits;
mod diff_body;
mod diff_cache;
mod diff_find;
mod diff_header;
mod diff_load;
mod diff_pane;
mod diff_pane_edit;
mod diff_pane_file;
mod diff_pane_reload;
mod diff_save;
mod diff_snippet;
mod diff_title;
mod diff_wrap;
mod files;
mod header;
mod held;
mod inspect;
mod inspect_view;
mod launch_select;
mod load;
mod lsp_jump;
mod lsp_nav;
mod lsp_preview;
mod lsp_preview_view;
mod lsp_staged;
mod lsp_view;
mod markdown_pane;
mod nav;
mod order;
#[cfg(test)]
pub mod probe;
mod search;
mod tree;
mod view;

use gpui::{Context, IntoElement, Render, Window, div, prelude::*};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::split::split;
use ui_kit_gpui::theme::palette;

pub use diff_load::{Source, spans};
pub use lsp_preview::{FileText, Preview};
pub use lsp_preview_view::{file_excerpt, note};

pub const BAR_HEIGHT: f32 = 32.0;
pub const COMPARE_HOW: &str = if cfg!(target_os = "macos") {
    "Pick two branches to compare: Cmd-click a second branch, or right-click a branch and choose Compare with the current branch."
} else {
    "Pick two branches to compare: Ctrl-click a second branch, or right-click a branch and choose Compare with the current branch."
};
pub use diff_pane::FileDiffPane;
pub use diff_pane_edit::PaneEvent;
pub use view::CompareView;

fn short_ref(name: &str) -> &str {
    ["refs/heads/", "refs/remotes/", "refs/tags/"]
        .iter()
        .find_map(|prefix| name.strip_prefix(prefix))
        .unwrap_or(name)
}

impl CompareView {
    pub fn diff_pane(&self) -> gpui::Entity<FileDiffPane> {
        self.diff.clone()
    }

    pub fn min_width(&self) -> f32 {
        self.splits
            .bottom
            .min_extent()
            .max(self.splits.commits.min_extent())
    }
}

impl Render for CompareView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = palette();
        let root = div()
            .size_full()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .bg(p.canvas);
        if self.refs.is_none() {
            return root
                .items_center()
                .justify_center()
                .text_color(p.text_dim)
                .child(COMPARE_HOW);
        }
        let commits = self.commits_area(cx).inspect_as("commit lists");
        let files = if self.inspect.is_some() {
            "commit files"
        } else {
            "file tree"
        };
        let files = self.files_area(cx).inspect_as(files);
        let diff = div()
            .size_full()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .children(self.conflict_bar())
            .child(div().flex_1().min_h_0().child(self.diff.clone()));
        let bottom = split("compare-bottom", &self.splits.bottom, files, diff);
        root.child(div().flex_1().min_h_0().child(split(
            "compare-top",
            &self.splits.top,
            commits,
            bottom,
        )))
    }
}
