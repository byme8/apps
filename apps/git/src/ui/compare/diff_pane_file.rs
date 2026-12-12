use gpui::{App, Context, SharedString};
use ui_kit_gpui::diff_view::DiffMode;

use super::diff_load::Source;
use super::diff_pane::FileDiffPane;
use super::diff_title::Title;

impl FileDiffPane {
    pub fn show_file(&mut self, path: String, cx: &mut Context<Self>) {
        self.view.update(cx, |v, cx| {
            v.set_mode(DiffMode::Unified, cx);
            v.set_collapse(false, cx);
            v.set_contents(true, cx);
        });
        let old = Source::Work(path.clone());
        let new = Source::Work(path.clone());
        self.show_sources(old, new, path, None, "Working tree", cx);
    }

    pub fn show_sources(
        &mut self,
        old: Source,
        new: Source,
        path: String,
        old_path: Option<String>,
        caption: &str,
        cx: &mut Context<Self>,
    ) {
        let caption = Some(SharedString::from(caption.to_string()));
        self.load(old, new, Title::new(path, old_path, caption), cx);
    }

    pub fn is_dirty(&self, cx: &App) -> bool {
        self.view.read(cx).is_dirty()
    }

    pub fn no_earlier_location(&mut self, cx: &mut Context<Self>) {
        self.lsp_note("There is no earlier location to go back to.", cx);
    }
}
