use std::path::Path;

use gpui::{
    AnyElement, App, Context, Div, SharedString, Window, div, prelude::*, px, transparent_black,
};
use ui_kit_gpui::path_fit::path_text;
use ui_kit_gpui::theme::{self, palette, radius, text};
use ui_kit_gpui::widgets::tip;
use ui_kit_gpui::{elevation, glyph, icons, menu};

use super::Details;
use super::context::context_section;
use super::group_notes::group_notes_row;
use super::place::WIDTH;
use super::settled::settled_row;
use super::started_by::started_by_row;
use crate::repository::{Repository, WebPage};
use crate::ui::pressable::pressable;

const SHOW_IN_GIT: &str = "Show the changes in Git";
const SECTION_PAD_X: f32 = 8.0;
const SECTION_PAD_TOP: f32 = 8.0;
const SECTION_PAD_BOTTOM: f32 = 10.0;
pub(super) const ROW_HEIGHT: f32 = 32.0;
pub(super) const ROW_PAD: f32 = 10.0;
pub(super) const ROW_GAP: f32 = 10.0;
pub(super) const GLYPH: f32 = 16.0;
const COUNT_GAP: f32 = 6.0;

pub(super) fn section() -> Div {
    div()
        .flex()
        .flex_col()
        .px(px(SECTION_PAD_X))
        .pt(px(SECTION_PAD_TOP))
        .pb(px(SECTION_PAD_BOTTOM))
}

pub(super) fn row(code: char, cx: &App) -> Div {
    bare_row().child(icons::glyph(code, GLYPH, palette().icon, cx))
}

pub(super) fn bare_row() -> Div {
    div()
        .flex()
        .items_center()
        .w_full()
        .h(px(ROW_HEIGHT))
        .px(px(ROW_PAD))
        .gap(px(ROW_GAP))
        .rounded(px(radius::BUTTON))
        .border_1()
        .border_color(transparent_black())
        .font_weight(theme::MEDIUM)
        .text_color(palette().text)
}

pub(super) fn name(label: impl Into<SharedString>) -> Div {
    div().flex_1().min_w_0().truncate().child(label.into())
}

fn home_shortened(folder: &Path) -> String {
    let inside =
        std::env::home_dir().and_then(|home| folder.strip_prefix(home).ok().map(Path::to_path_buf));
    match inside {
        Some(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Some(rest) => Path::new("~").join(rest).display().to_string(),
        None => folder.display().to_string(),
    }
}

fn folder_row(folder: &Path, cx: &App) -> impl IntoElement {
    let shown = home_shortened(folder);
    let opened = folder.to_path_buf();
    let label = div()
        .flex_1()
        .min_w_0()
        .child(path_text("details-folder-path", shown));
    pressable(
        row(glyph::FOLDER, cx).id("details-folder"),
        "Open the folder",
    )
    .hover(|s| s.bg(palette().raised_hover))
    .child(label)
    .on_click(move |_, _, cx| cx.open_with_system(&opened))
}

fn changes_row(repository: &Repository, cx: &App) -> AnyElement {
    let p = palette();
    let changes = &repository.changes;
    let label = match changes.files {
        0 => "No changes".to_string(),
        1 => "1 file changed".to_string(),
        files => format!("{files} files changed"),
    };
    let has_lines = changes.added + changes.removed > 0;
    let counts = has_lines.then(|| {
        div()
            .flex_none()
            .flex()
            .gap(px(COUNT_GAP))
            .text_size(px(text::SMALL))
            .child(
                div()
                    .text_color(p.success)
                    .child(format!("+{}", changes.added)),
            )
            .child(
                div()
                    .text_color(p.danger_text)
                    .child(format!("-{}", changes.removed)),
            )
    });
    let row = row(glyph::GIT_DIFF, cx);
    let Some(git) = repository.git_app.clone() else {
        return row.child(name(label)).children(counts).into_any_element();
    };
    pressable(row.id("details-changes"), SHOW_IN_GIT)
        .hover(|s| s.bg(palette().raised_hover))
        .hoverable_tooltip(tip(SHOW_IN_GIT))
        .child(name(label))
        .children(counts)
        .on_click(move |_, _, _| {
            let git = git.clone();
            std::thread::spawn(move || git.show_changes());
        })
        .into_any_element()
}

fn web_row(web: &WebPage, cx: &App) -> impl IntoElement {
    let label = format!("Open on {}", web.site);
    let code = if web.is_github {
        glyph::GITHUB_LOGO
    } else {
        glyph::GLOBE
    };
    let url = web.url.clone();
    pressable(row(code, cx).id("details-web"), label.clone())
        .hover(|s| s.bg(palette().raised_hover))
        .hoverable_tooltip(tip(web.url.clone()))
        .child(name(label))
        .on_click(move |_, _, cx| cx.open_url(&url))
}

fn repository_section(repository: &Repository, cx: &App) -> Div {
    let branch = row(glyph::GIT_BRANCH, cx)
        .id("details-branch")
        .hoverable_tooltip(tip(repository.branch.clone()))
        .child(name(repository.branch.clone()));
    section()
        .border_t_1()
        .border_color(palette().line)
        .child(branch)
        .child(changes_row(repository, cx))
        .children(repository.web.as_ref().map(|web| web_row(web, cx)))
}

impl Render for Details {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = palette();
        let sub_agents = self.sub_agents_section(window, cx);
        let shown = &self.shown;
        let started_by = shown.started_by.as_ref();
        let started_by = started_by.map(|started_by| started_by_row(started_by, cx));
        let settled = shown.is_settled.then(|| settled_row(cx));
        let group = shown.group.as_ref();
        let group_notes = group.map(|group| group_notes_row(group, cx));
        div()
            .id("thread-details")
            .occlude()
            .flex()
            .flex_col()
            .w(px(WIDTH))
            .rounded(px(radius::COMPOSER))
            .border_1()
            .border_color(menu::edge())
            .bg(p.popover)
            .shadow(elevation::card())
            .text_size(px(text::BODY))
            .line_height(px(text::LINE_BODY))
            .child(
                section()
                    .child(folder_row(&shown.folder, cx))
                    .children(started_by)
                    .children(settled)
                    .children(group_notes),
            )
            .children(
                self.repository
                    .as_ref()
                    .map(|repository| repository_section(repository, cx)),
            )
            .children(shown.usage.map(context_section))
            .children(sub_agents)
    }
}
