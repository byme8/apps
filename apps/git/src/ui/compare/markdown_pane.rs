use std::time::Duration;

use gpui::{AnyElement, App, Axis, Context, Entity, Task, div, prelude::*};
use ui_kit_gpui::diff_view::{DiffView, Side};
use ui_kit_gpui::markdown::{self, Block};
use ui_kit_gpui::markdown_select::MarkdownText;
use ui_kit_gpui::split::{SplitState, split};
use ui_kit_gpui::widgets::{Segment, quiet_button, segmented, tip};

use super::diff_cache::stamp;
use super::diff_load::Source;
use super::diff_pane::{FileDiffPane, PaneState};

pub const LIVE_DEBOUNCE: Duration = Duration::from_millis(150);
pub const SPLIT_RATIO: f32 = 0.5;
pub const SPLIT_MIN: f32 = 240.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MdMode {
    Edit,
    Split,
    Preview,
}

const MODES: [(MdMode, &str, &str); 3] = [
    (MdMode::Edit, "Edit", "Show the Markdown source"),
    (
        MdMode::Split,
        "Split",
        "Show the source and the rendered Markdown side by side",
    ),
    (MdMode::Preview, "Preview", "Show the rendered Markdown"),
];

pub struct MarkdownPreview {
    active: bool,
    mode: MdMode,
    text: Option<Entity<MarkdownText>>,
    parsed: Option<u64>,
    split: SplitState,
    _live: Option<Task<()>>,
}

impl Default for MarkdownPreview {
    fn default() -> Self {
        Self {
            active: false,
            mode: MdMode::Edit,
            text: None,
            parsed: None,
            split: SplitState::ratio(Axis::Horizontal, SPLIT_RATIO, SPLIT_MIN, SPLIT_MIN),
            _live: None,
        }
    }
}

pub fn is_markdown(path: &str) -> bool {
    let ext = path.rsplit_once('.').map_or("", |(_, e)| e);
    ext.eq_ignore_ascii_case("md") || ext.eq_ignore_ascii_case("markdown")
}

fn source_text(view: &Entity<DiffView>, cx: &App) -> String {
    view.read(cx).side_lines(Side::New).join("\n")
}

impl FileDiffPane {
    pub(super) fn markdown_loaded(&mut self, cx: &mut Context<Self>) {
        let active = matches!(self.state, PaneState::Ready)
            && self.image.is_none()
            && self.title.as_ref().is_some_and(|t| is_markdown(&t.path));
        if !active {
            let split = self.markdown.split.clone();
            self.markdown = MarkdownPreview {
                split,
                ..Default::default()
            };
            return;
        }
        if !self.same_file || !self.markdown.active {
            self.markdown.text = None;
            self.markdown.mode = if self.is_file_tab() {
                MdMode::Preview
            } else {
                MdMode::Edit
            };
        }
        self.markdown.active = true;
        self.refresh_markdown(cx);
    }

    fn is_file_tab(&self) -> bool {
        self.shown_sources
            .as_ref()
            .is_some_and(|p| matches!(p.new, Source::Work(_)) && p.old == p.new)
    }

    fn refresh_markdown(&mut self, cx: &mut Context<Self>) {
        if self.markdown_shown() {
            let text = source_text(&self.view, cx);
            self.markdown.parsed = Some(stamp(&text));
            self.show_markdown(markdown::parse(&text), cx);
        }
    }

    fn show_markdown(&mut self, blocks: Vec<Block>, cx: &mut Context<Self>) {
        self.markdown
            .text
            .get_or_insert_with(|| {
                cx.new(|cx| {
                    MarkdownText::new(cx)
                        .scrollable()
                        .with_label("Markdown preview")
                })
            })
            .clone()
            .update(cx, |text, cx| text.set_blocks(blocks, cx));
    }

    pub(super) fn on_view_changed(&mut self, _: Entity<DiffView>, cx: &mut Context<Self>) {
        cx.notify();
        if self.markdown.mode != MdMode::Split || !self.markdown.active {
            return;
        }
        if self.markdown._live.is_some() {
            return;
        }
        self.markdown._live = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(LIVE_DEBOUNCE).await;
            let Ok((text, known)) =
                this.update(cx, |p, cx| (source_text(&p.view, cx), p.markdown.parsed))
            else {
                return;
            };
            let hash = stamp(&text);
            let blocks = if known == Some(hash) {
                None
            } else {
                Some(
                    cx.background_spawn(async move { markdown::parse(&text) })
                        .await,
                )
            };
            let _ = this.update(cx, |p, cx| {
                p.markdown._live = None;
                if let Some(blocks) = blocks {
                    p.show_markdown(blocks, cx);
                    p.markdown.parsed = Some(hash);
                    cx.notify();
                }
            });
        }));
    }

    pub(super) fn showing_markdown(&self) -> bool {
        self.markdown.active && self.markdown.mode == MdMode::Preview
    }

    pub(super) fn markdown_shown(&self) -> bool {
        self.markdown.active && self.markdown.mode != MdMode::Edit
    }

    pub(super) fn body_label(&self) -> &'static str {
        match self.state {
            PaneState::Ready if self.showing_image() => "image preview",
            PaneState::Ready if self.showing_markdown() => "markdown preview",
            PaneState::Ready if self.markdown_shown() => "markdown split",
            _ => "diff body",
        }
    }

    pub(super) fn markdown_body(&self, _: &App) -> AnyElement {
        let rendered = div()
            .size_full()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .children(self.markdown.text.clone());
        let body = div().flex_1().min_h_0().min_w_0().flex().flex_col();
        if self.markdown.mode != MdMode::Split {
            return body.child(rendered).into_any_element();
        }
        let source = div().size_full().min_w_0().child(self.view.clone());
        body.child(split(
            "markdown-split",
            &self.markdown.split,
            source,
            rendered,
        ))
        .into_any_element()
    }

    fn set_markdown_mode(&mut self, mode: MdMode, cx: &mut Context<Self>) {
        self.markdown.mode = mode;
        self.markdown.text = None;
        self.refresh_markdown(cx);
        cx.notify();
    }

    pub(super) fn preview_toggle(&self, ready: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !ready {
            return None;
        }
        if self.markdown.active {
            let pane = cx.entity().downgrade();
            let active = MODES.iter().position(|m| m.0 == self.markdown.mode);
            let items = MODES.iter().map(|(_, l, h)| Segment::new(*l).tooltip(*h));
            let control = segmented("diff-markdown-mode", items, active.unwrap_or(0), {
                move |i, _, cx| {
                    let _ = pane.update(cx, |p, cx| p.set_markdown_mode(MODES[i].0, cx));
                }
            });
            return Some(control.flex_none().into_any_element());
        }
        if self.image.is_none() || !self.has_text {
            return None;
        }
        let (label, hint) = match self.showing_image() {
            true => ("Rendered", "Show the SVG source as a text diff"),
            false => ("Text", "Show the rendered image"),
        };
        let button = quiet_button("diff-svg-mode", label, true)
            .flex_none()
            .hoverable_tooltip(tip(hint))
            .on_click(cx.listener(|this, _, _, cx| {
                this.show_text = !this.show_text;
                cx.notify();
            }));
        Some(button.into_any_element())
    }
}
