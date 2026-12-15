use gpui::{App, Div, Rgba, SharedString, Window, div, prelude::*, px, rgb};

use crate::diff_view_render::mono_family;
use crate::theme::{self, ModeKind, palette, space, text};

pub const LETTER_WIDTH: f32 = 18.0;
pub const DIR_GAP: f32 = 6.0;
pub const CONFLICT_DARK: u32 = 0xFFD27A;
pub const CONFLICT_LIGHT: u32 = 0x7A4A00;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FileStatus {
    Added,
    Modified,
    Deleted,
    Renamed,
    TypeChanged,
    Untracked,
    Conflict,
}

impl FileStatus {
    pub const ALL: [FileStatus; 7] = [
        FileStatus::Added,
        FileStatus::Modified,
        FileStatus::Deleted,
        FileStatus::Renamed,
        FileStatus::TypeChanged,
        FileStatus::Untracked,
        FileStatus::Conflict,
    ];

    pub fn from_letter(letter: char) -> Option<FileStatus> {
        FileStatus::ALL.into_iter().find(|s| s.letter() == letter)
    }

    pub fn letter(self) -> char {
        match self {
            FileStatus::Added => 'A',
            FileStatus::Modified => 'M',
            FileStatus::Deleted => 'D',
            FileStatus::Renamed => 'R',
            FileStatus::TypeChanged => 'T',
            FileStatus::Untracked => 'U',
            FileStatus::Conflict => '!',
        }
    }

    pub fn describe(self) -> &'static str {
        match self {
            FileStatus::Added => "added",
            FileStatus::Modified => "modified",
            FileStatus::Deleted => "deleted",
            FileStatus::Renamed => "renamed",
            FileStatus::TypeChanged => "type changed",
            FileStatus::Untracked => "untracked",
            FileStatus::Conflict => "conflict",
        }
    }

    pub fn color(self) -> Rgba {
        let p = palette();
        match self {
            FileStatus::Added | FileStatus::Untracked => p.success,
            FileStatus::Deleted => p.danger_text,
            FileStatus::Modified | FileStatus::Renamed => p.modified,
            FileStatus::TypeChanged => p.text_dim,
            FileStatus::Conflict => conflict_color(),
        }
    }
}

pub fn conflict_color() -> Rgba {
    match theme::mode() {
        ModeKind::Dark => rgb(CONFLICT_DARK),
        ModeKind::Light => rgb(CONFLICT_LIGHT),
    }
}

#[derive(IntoElement)]
pub struct StatusCell {
    status: FileStatus,
    name: SharedString,
    dir: Option<SharedString>,
    strong: bool,
}

impl StatusCell {
    pub fn new(status: FileStatus, name: impl Into<SharedString>) -> Self {
        StatusCell {
            status,
            name: name.into(),
            dir: None,
            strong: false,
        }
    }

    pub fn dir(mut self, dir: impl Into<SharedString>) -> Self {
        let dir = dir.into();
        self.dir = (!dir.is_empty()).then_some(dir);
        self
    }

    pub fn strong(mut self, strong: bool) -> Self {
        self.strong = strong;
        self
    }
}

pub fn status_letter(status: FileStatus, cx: &App) -> Div {
    div()
        .flex_none()
        .w(px(LETTER_WIDTH))
        .font_family(mono_family(cx))
        .text_size(px(text::MONOSPACE))
        .text_color(status.color())
        .child(status.letter().to_string())
}

impl RenderOnce for StatusCell {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = palette();
        div()
            .flex()
            .flex_1()
            .min_w_0()
            .items_baseline()
            .whitespace_nowrap()
            .child(status_letter(self.status, cx))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_color(if self.strong { p.text_strong } else { p.text })
                    .child(self.name),
            )
            .when_some(self.dir, |d, dir| {
                d.child(
                    div()
                        .flex_1()
                        .min_w(px(space::ITEM_X))
                        .ml(px(DIR_GAP))
                        .truncate()
                        .text_size(px(text::SMALL))
                        .text_color(if self.strong {
                            p.text_strong
                        } else {
                            p.text_dim
                        })
                        .child(dir),
                )
            })
    }
}
