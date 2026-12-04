use gpui::{AnyElement, ClickEvent, Context, Rgba, SharedString, Stateful, div, prelude::*, px};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::widgets::{button, labelled, meter, tip};
use ui_kit_gpui::{glyph, icons};

use crate::app::{Action, App};
use crate::devices::Mic;
use crate::theme::{self, text};

const METER: f32 = 90.0;
const MIC_MIN: f32 = 80.0;
const MIC_MAX: f32 = 240.0;

pub fn recording_device(app: &App) -> Option<String> {
    let device = app.recording.as_ref()?.live.device.lock().unwrap().clone();
    (!device.is_empty()).then_some(device)
}

pub fn level(app: &App) -> Option<AnyElement> {
    let r = app.recording.as_ref()?;
    let level = r.live.take_level();
    let pal = theme::palette();
    let color = if level > 0.98 {
        pal.danger
    } else {
        pal.success
    };
    let bar = div()
        .flex_none()
        .w(px(METER))
        .opacity(app.phase.live)
        .child(meter(level.clamp(0.0, 1.0), color))
        .inspect_as("level meter");
    Some(bar.into_any_element())
}

pub fn microphone(app: &App, cx: &mut Context<App>) -> Stateful<gpui::Div> {
    let ranked = app
        .settings
        .priority
        .iter()
        .find(|m| m.enabled && app.mics.iter().any(|p| p.id == m.id));
    let pal = theme::palette();
    let (name, color) = match (recording_device(app), ranked) {
        (Some(name), _) => (name, pal.danger_text),
        (None, Some(mic)) => (mic.name.clone(), pal.text),
        (None, None) => ("No microphone".to_string(), pal.text_dim),
    };
    let name = SharedString::from(name);
    labelled(
        button("microphone", SharedString::default(), true),
        format!("Microphones: {name}"),
    )
    .flex_shrink(1.0)
    .min_w(px(MIC_MIN))
    .max_w(px(MIC_MAX))
    .child(icons::glyph(glyph::MICROPHONE, text::BODY, color, cx))
    .child(
        div()
            .ml(px(8.0))
            .min_w_0()
            .truncate()
            .text_color(color)
            .child(name),
    )
    .hoverable_tooltip(tip("Microphones and their order"))
    .on_click(cx.listener(|app, _: &ClickEvent, window, cx| {
        app.apply(Action::Mics, window, cx);
        cx.notify();
    }))
}

pub fn mic_state(app: &App, mic: &Mic) -> (Rgba, &'static str) {
    let present = app.mics.iter().any(|m| m.id == mic.id);
    let in_use = recording_device(app).as_deref() == Some(mic.name.as_str());
    let pal = theme::palette();
    match (in_use, present) {
        (true, _) => (pal.danger_text, "recording"),
        (false, true) if mic.enabled => (pal.text, "connected"),
        (false, true) => (pal.text_dim, "connected"),
        (false, false) => (pal.text_dim, "not connected"),
    }
}
