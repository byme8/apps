use gpui::{AnyElement, ClickEvent, Context, IntoElement, Rgba, SharedString, div, prelude::*, px};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::theme::{palette, space};
use ui_kit_gpui::widgets::{button, meter};

use crate::mic_test::TestPhase;
use crate::photo::{self, Privacy};
use crate::webcam_window::{MicState, WebcamWindow};
use crate::webcam_window_picker::{Pick, section_label};

const CLIP: f32 = 0.98;
const STATUS_MIN: f32 = 80.0;
const TEST_MIN: f32 = 96.0;

fn note(color: Rgba, text: impl Into<SharedString>) -> AnyElement {
    div()
        .flex_1()
        .min_w_0()
        .truncate()
        .text_color(color)
        .child(text.into())
        .into_any_element()
}

impl WebcamWindow {
    pub fn mic_row(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let p = palette();
        let picker = (!self.mics.is_empty()).then(|| self.picker(Pick::Mic, cx));
        let (status, action): (AnyElement, Option<AnyElement>) = match &self.listen {
            MicState::Live(listen) => {
                let color = if self.level > CLIP {
                    p.danger
                } else {
                    p.success
                };
                let bar = div()
                    .flex_1()
                    .min_w(px(STATUS_MIN))
                    .child(meter(self.level.clamp(0.0, 1.0), color))
                    .inspect_as("level meter");
                let phase = listen.phase();
                let label = match phase {
                    TestPhase::Recording(_) => "Recording…",
                    TestPhase::Playing(_) => "Playing…",
                    _ => "Test",
                };
                let test = button("mic-test", label, phase == TestPhase::Idle)
                    .min_w(px(TEST_MIN))
                    .on_click(cx.listener(|w: &mut Self, _: &ClickEvent, _, _| {
                        if let MicState::Live(listen) = &w.listen {
                            listen.test();
                        }
                    }));
                (bar.into_any_element(), Some(test.into_any_element()))
            }
            MicState::Starting => (note(p.text_dim, "Starting the microphone..."), None),
            MicState::NoMic => (note(p.text_dim, "No microphone found"), None),
            MicState::Denied => {
                let open = button("mic-privacy", "Open privacy settings", true)
                    .on_click(|_: &ClickEvent, _, _| photo::open_privacy(Privacy::Microphone));
                (
                    note(p.text_dim, "Start is not allowed to use the microphone."),
                    Some(open.into_any_element()),
                )
            }
            MicState::Failed(e) => (
                note(p.danger_text, format!("The microphone did not start: {e}")),
                None,
            ),
        };
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(space::INSET_PAD))
            .min_h(px(space::CONTROL_HEIGHT))
            .child(section_label("Microphone"))
            .children(picker)
            .child(status)
            .children(action)
    }
}
