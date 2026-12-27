use std::path::Path;

use gpui::{App, AppContext, Context, Entity};
use ui_kit_gpui::markdown_select::MarkdownText;

use super::pane::Pane;

pub fn selectable(
    label: &'static str,
    shown: impl Into<String>,
    cx: &mut Context<Pane>,
) -> Entity<MarkdownText> {
    let shown = shown.into();
    cx.new(|cx| {
        let mut text = MarkdownText::new(cx)
            .with_label(label)
            .with_inherited_text();
        text.set_plain(shown, cx);
        text
    })
}

pub fn selectable_path(path: &Path, cx: &mut Context<Pane>) -> Entity<MarkdownText> {
    let shown = path.display().to_string();
    let name = path.file_name().map_or(0, |name| name.len());
    let folder = shown.len().saturating_sub(name);
    let folder = if shown.is_char_boundary(folder) {
        folder
    } else {
        0
    };
    let text = selectable("Path", shown, cx);
    text.update(cx, |text, cx| text.dim(0..folder, cx));
    text
}

pub fn selected_in<'a>(
    mut texts: impl Iterator<Item = &'a Entity<MarkdownText>>,
    cx: &App,
) -> Option<String> {
    texts.find_map(|text| text.read(cx).selected_text())
}
