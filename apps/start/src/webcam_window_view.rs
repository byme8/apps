use gpui::{
    AnyElement, ClickEvent, Context, IntoElement, KeyDownEvent, ObjectFit, Render, SharedString,
    Window, div, img, prelude::*, px,
};
use ui_kit_gpui::chrome::{
    app_mark, breadcrumb, leading_inset, top_row, window_controls, window_edges,
};
use ui_kit_gpui::focus::focus_home;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::theme::{fonts, palette, radius, space, stroke, text};
use ui_kit_gpui::widgets::{button, primary_button, quiet_button, tip};

use crate::env_window::PAGE_PAD;
use crate::photo::{self, Privacy};
use crate::webcam_window::{CamState, PhotoNote, TITLE, WebcamWindow};
use crate::webcam_window_picker::{Pick, section_label};

const BLOCKED_MAX: f32 = 400.0;

#[cfg(target_os = "macos")]
const REVEAL: &str = "Show in Finder";
#[cfg(not(target_os = "macos"))]
const REVEAL: &str = "Show in Explorer";

fn blocked(id: &'static str, message: SharedString, settings: Option<Privacy>) -> impl IntoElement {
    let p = palette();
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(space::INSET_PAD))
        .px(px(PAGE_PAD))
        .max_w(px(BLOCKED_MAX))
        .text_center()
        .text_color(p.text_dim)
        .child(message)
        .children(settings.map(|which| {
            button(id, "Open privacy settings", true)
                .on_click(move |_: &ClickEvent, _, _| photo::open_privacy(which))
        }))
}

impl WebcamWindow {
    fn photo_note(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let p = palette();
        let slot = div()
            .flex_1()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(space::ITEM_X));
        match self.photo.as_ref() {
            None => slot,
            Some(PhotoNote::Saved(path)) => {
                let shown = path.clone();
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                slot.child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_color(p.text_dim)
                        .child(format!("Saved {name}")),
                )
                .child(
                    quiet_button("photo-reveal", REVEAL, true).on_click(
                        cx.listener(move |_, _: &ClickEvent, _, _| photo::reveal(&shown)),
                    ),
                )
            }
            Some(PhotoNote::Failed(e)) => slot.min_w_0().child(
                div()
                    .id("photo-failed")
                    .min_w_0()
                    .truncate()
                    .text_color(p.danger_text)
                    .child(e.clone())
                    .tooltip(tip(e.clone())),
            ),
        }
    }

    fn camera_row(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let p = palette();
        let live = matches!(self.cam, CamState::Live) && self.last.is_some();
        let picker = (!self.cameras.is_empty()).then(|| self.picker(Pick::Camera, cx));
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(space::INSET_PAD))
            .child(section_label("Camera"))
            .children(picker)
            .child(self.photo_note(cx).inspect_as("photo note"))
            .child(
                primary_button("take-photo", "Take photo", p.accent, live)
                    .on_click(cx.listener(|w: &mut Self, _: &ClickEvent, _, cx| w.take_photo(cx))),
            )
    }

    fn preview(&self) -> AnyElement {
        let p = palette();
        let frame = div()
            .flex_1()
            .min_h_0()
            .flex()
            .items_center()
            .justify_center();
        let body: AnyElement = match (&self.cam, &self.image) {
            (CamState::Live, Some(image)) => {
                return frame
                    .child(
                        img(image.clone())
                            .size_full()
                            .object_fit(ObjectFit::Contain)
                            .rounded(px(radius::CARD)),
                    )
                    .into_any_element();
            }
            (CamState::Live | CamState::Starting, _) => div()
                .text_color(p.text_dim)
                .child("Starting the camera...")
                .into_any_element(),
            (CamState::NoCamera, _) => div()
                .text_color(p.text_dim)
                .child("No camera found")
                .into_any_element(),
            (CamState::Denied, _) => blocked(
                "camera-privacy",
                "Start is not allowed to use the camera.".into(),
                Some(Privacy::Camera),
            )
            .into_any_element(),
            (CamState::Failed(e), _) => blocked(
                "camera-failed",
                format!("The camera did not start: {e}").into(),
                None,
            )
            .into_any_element(),
        };
        frame
            .rounded(px(radius::CARD))
            .overflow_hidden()
            .bg(p.popover)
            .border_1()
            .border_color(p.line)
            .child(body)
            .into_any_element()
    }
}

impl Render for WebcamWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ui_kit_gpui::inspect::begin_frame(false, cx);
        let p = palette();
        let top = top_row("webcam-top", &self.title)
            .pl(px(leading_inset()))
            .gap(px(space::ITEM_X * 2.0))
            .child(app_mark(crate::icons::MAGNIFYING_GLASS, "Start", cx))
            .child(div().flex_1().min_w_0().child(breadcrumb(&[TITLE])))
            .child(window_controls(window, p.canvas));
        let page = div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(space::INSET_PAD))
            .px(px(PAGE_PAD))
            .pt(px(4.0))
            .pb(px(PAGE_PAD))
            .child(self.camera_row(cx).inspect_as("camera"))
            .child(self.preview().inspect_as("preview"))
            .child(div().flex_none().h(px(stroke::HAIRLINE)).bg(p.line))
            .child(self.mic_row(cx).inspect_as("microphone"));
        focus_home(div().id("webcam"), &self.focus)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|w, e: &KeyDownEvent, window, cx| {
                if e.keystroke.key == "escape" {
                    w.release(cx);
                    window.remove_window();
                }
            }))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(p.canvas)
            .font_family(fonts(cx).body.clone())
            .text_size(px(text::BODY))
            .text_color(p.text)
            .child(top.inspect_as("title"))
            .child(page)
            .child(window_edges(window))
            .children(self.menu.as_ref().map(|(menu, _)| menu.clone()))
            .child(ui_kit_gpui::snapshot::probe())
    }
}
