use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui::{
    AnyElement, Bounds, Context, Pixels, SharedString, Window, canvas, div, prelude::*, px,
};
use ui_kit_gpui::snapshot;
use ui_kit_gpui::theme::{self, palette, radius, space, text};
use ui_kit_gpui::widgets::tip_above;

use super::copy::Copy;
use super::{Pane, PaneEvent};
use crate::thread::opening::Picked;
use crate::thread::state::State;
use crate::ui::pressable::pressable;
use crate::ui::sidebar::model::folder_name;

const ASKED: &str = "What should we build in";
const SIZE: f32 = 30.0;
const LINE: f32 = 38.0;
const SIZE_SMALL: f32 = 22.0;
const LINE_SMALL: f32 = 30.0;
const SMALL_BELOW: f32 = 720.0;
const CENTRED_FROM: f32 = 544.0;
const WORD_GAP: f32 = 8.0;
const NAME_PAD: f32 = 4.0;
const HEADLINE_BELOW: f32 = 20.0;

#[derive(Default)]
pub struct Hero {
    is_draft: bool,
    place: Option<SharedString>,
    anchor: Rc<Cell<Option<Bounds<Pixels>>>>,
}

pub(super) fn roots(folder: &Path) -> Vec<PathBuf> {
    std::iter::once(folder.to_path_buf())
        .chain(folder.canonicalize())
        .collect()
}

impl Pane {
    pub fn mark_draft(&mut self) {
        self.hero.is_draft = true;
    }

    pub fn show_place(&mut self, line: Option<SharedString>, cx: &mut Context<Self>) {
        if self.hero.place != line {
            self.hero.place = line;
            cx.notify();
        }
    }

    pub fn move_to(&mut self, folder: PathBuf, cx: &mut Context<Self>) {
        self.leave(cx);
        self.roots = roots(&folder);
        self.folder = folder;
        self.options.kept = None;
        self.forget_files();
        self.read_offers(cx);
        if self.composer.has_text(cx) {
            self.wake(cx);
        }
        cx.notify();
    }

    pub fn start_over(&mut self, picked: Picked, cx: &mut Context<Self>) {
        self.thread.wants(picked);
        self.leave(cx);
        self.options.kept = None;
        self.read_offers(cx);
        if self.composer.has_text(cx) {
            self.wake(cx);
        }
        cx.notify();
    }

    pub(super) fn shows_hero(&self) -> bool {
        let has_failed = matches!(self.thread.state(), State::Failed(_))
            || matches!(self.copy.state, Copy::Unreadable(_));
        self.hero.is_draft && self.conversation.is_empty() && !has_failed
    }

    fn folder_button(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let p = palette();
        let anchor = self.hero.anchor.clone();
        let place = canvas(
            move |bounds, _, _| anchor.set(Some(bounds)),
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0();
        let name = folder_name(&self.folder);
        let line = div()
            .min_w_0()
            .truncate()
            .border_b_1()
            .border_color(p.line_strong)
            .child(name.clone());
        let button = pressable(div().id("draft-folder"), format!("Folder: {name}"))
            .flex()
            .min_w_0()
            .max_w_full()
            .px(px(NAME_PAD))
            .rounded(px(radius::ROW))
            .font_weight(theme::MEDIUM)
            .hover(move |s| s.bg(p.control_hover))
            .child(line)
            .child(place)
            .on_click(cx.listener(|pane, _, _, cx| {
                cx.emit(PaneEvent::PickFolder(pane.hero.anchor.get()));
            }));
        tip_above(button, self.folder.display().to_string())
    }

    pub(super) fn hero(
        &self,
        about: Option<&'static str>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = palette();
        let (size, line) = if window.viewport_size().width < px(SMALL_BELOW) {
            (SIZE_SMALL, LINE_SMALL)
        } else {
            (SIZE, LINE)
        };
        let headline = div()
            .max_w_full()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_center()
            .text_size(px(size))
            .line_height(px(line))
            .text_color(p.text)
            .child(div().pr(px(WORD_GAP - NAME_PAD)).child(ASKED))
            .child(self.folder_button(cx))
            .child(div().ml(px(-NAME_PAD)).child("?"));
        let dim = || {
            div()
                .text_size(px(text::BODY))
                .line_height(px(text::LINE_BODY))
                .text_color(p.text_dim)
        };
        let place = self.hero.place.clone().map(|line| {
            dim()
                .relative()
                .max_w_full()
                .truncate()
                .children(snapshot::control("place", &line, true))
                .child(line)
        });
        let about = about.map(|about| dim().child(about));
        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_hidden()
            .flex()
            .flex_col()
            .items_center()
            .justify_end()
            .gap(px(space::ITEM_Y))
            .px(px(space::GUTTER))
            .pb(px(HEADLINE_BELOW))
            .child(headline)
            .children(place)
            .children(about)
            .into_any_element()
    }
}

pub(super) fn below(window: &Window) -> Option<AnyElement> {
    let is_centred = window.viewport_size().height >= px(CENTRED_FROM);
    is_centred.then(|| div().flex_1().min_h_0().into_any_element())
}
