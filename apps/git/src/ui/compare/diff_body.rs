use std::sync::Arc;
use std::time::Duration;

use gpui::{AnyElement, App, Div, Image, ObjectFit, StyledImage, Window, div, img, prelude::*, px};
use ui_kit_gpui::spinner::spinner;
use ui_kit_gpui::theme::{palette, space, text};

use super::diff_load::ImagePair;
use super::diff_pane::{FileDiffPane, PaneState, SPINNER_SIZE};
use crate::ui::format;

const HOLD: Duration = Duration::from_millis(200);

fn image_side(label: &str, side: Option<&(Arc<Image>, u64)>) -> Option<Div> {
    let p = palette();
    let (image, size) = side?;
    let caption = format!("{label} · {}", format::bytes(*size));
    let picture = img(image.clone())
        .size_full()
        .object_fit(ObjectFit::ScaleDown)
        .with_fallback(|| {
            div()
                .text_color(palette().text_dim)
                .child("This image could not be shown.")
                .into_any_element()
        });
    Some(
        div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(space::ITEM_Y))
            .child(
                div()
                    .flex_none()
                    .text_size(px(text::SMALL))
                    .text_color(p.text_dim)
                    .child(caption),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(picture),
            ),
    )
}

fn image_pair(pair: &ImagePair) -> AnyElement {
    let (old_label, new_label) = match (&pair.old, &pair.new) {
        (Some(_), Some(_)) => ("Before", "After"),
        (None, _) => ("", "Added"),
        (_, None) => ("Deleted", ""),
    };
    div()
        .flex_1()
        .min_h_0()
        .min_w_0()
        .flex()
        .gap(px(space::INSET_PAD))
        .p(px(space::INSET_PAD))
        .children(image_side(old_label, pair.old.as_ref()))
        .children(image_side(new_label, pair.new.as_ref()))
        .into_any_element()
}

impl FileDiffPane {
    pub(super) fn release_images(&mut self, cx: &mut gpui::App) {
        let Some(pair) = self.image.take() else {
            return;
        };
        for (image, _) in [pair.old, pair.new].into_iter().flatten() {
            image.remove_asset(cx);
        }
    }

    pub(super) fn text_visible(&self) -> bool {
        match self.state {
            PaneState::Ready => true,
            PaneState::Loading { since, held } => held && since.elapsed() < HOLD,
            PaneState::Idle | PaneState::Note(_) => false,
        }
    }

    pub(super) fn body(&self, window: &mut Window, cx: &App) -> AnyElement {
        let p = palette();
        let centered = || {
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .items_center()
                .justify_center()
                .text_color(p.text_dim)
        };
        match &self.state {
            PaneState::Idle => centered()
                .child("Select a file to see its changes.")
                .into_any_element(),
            PaneState::Loading { since, held } => {
                window.request_animation_frame();
                if since.elapsed() < HOLD {
                    let old = held.then(|| self.view.clone());
                    return div()
                        .relative()
                        .flex_1()
                        .min_h_0()
                        .min_w_0()
                        .children(old)
                        .child(div().absolute().inset_0().occlude())
                        .into_any_element();
                }
                let now = self.started.elapsed().as_secs_f64();
                centered()
                    .child(spinner(now, SPINNER_SIZE, p.text_dim))
                    .into_any_element()
            }
            PaneState::Note(note) => centered()
                .px(px(space::INSET_PAD))
                .child(note.clone())
                .into_any_element(),
            PaneState::Ready => match self.image.as_ref().filter(|_| self.showing_image()) {
                Some(pair) => image_pair(pair),
                None if self.markdown_shown() => self.markdown_body(cx),
                None => div()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .child(self.view.clone())
                    .into_any_element(),
            },
        }
    }
}
