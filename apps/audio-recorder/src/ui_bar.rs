use gpui::{
    AnyElement, ClickEvent, Context, ElementId, Rgba, SharedString, Stateful, Window, div, prelude::*, px,
};
use ui_kit_gpui::chrome::{self as kit, TITLE_HEIGHT};
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::widgets::{button, divider, icon_button, labelled, meter, tip};
use ui_kit_gpui::{glyph, icons};

use crate::app::{Action, App, Target};
use crate::theme::{self, text};

const METER: f32 = 90.0;
const MIC_MIN: f32 = 80.0;
const MIC_MAX: f32 = 240.0;
const STATUS_PAD_X: f32 = 14.0;
const STATUS_PAD_Y: f32 = 5.0;
const STATUS_ROW: f32 = 28.0;

pub fn icon_with(
    id: impl Into<ElementId>,
    glyph: char,
    color: Option<Rgba>,
    tip_text: &str,
    enabled: bool,
    cx: &mut Context<App>,
    f: impl Fn(&mut App, &mut Window, &mut Context<App>) + 'static,
) -> Stateful<gpui::Div> {
    let name = tip_text.split("   ").next().unwrap_or(tip_text).to_owned();
    let b = labelled(icon_button(id, glyph, color, enabled), name).tooltip(tip(tip_text.to_owned()));
    if !enabled {
        return b;
    }
    b.on_click(cx.listener(move |app, _: &ClickEvent, window, cx| {
        cx.stop_propagation();
        f(app, window, cx);
        cx.notify();
    }))
}

pub fn icon(
    id: impl Into<ElementId>,
    glyph: char,
    color: Option<Rgba>,
    tip_text: &str,
    enabled: bool,
    cx: &mut Context<App>,
    action: Action,
) -> Stateful<gpui::Div> {
    icon_with(id, glyph, color, tip_text, enabled, cx, move |app, window, cx| {
        app.apply(action.clone(), window, cx)
    })
}

fn gap(width: f32) -> gpui::Div {
    divider().mx(px(width))
}

pub fn title(app: &App, window: &mut Window, cx: &mut Context<App>) -> AnyElement {
    let any = !app.project.tracks.is_empty();
    let mut content = kit::title_content()
        .child(theme::strong(app.project.name.clone(), text::BODY, theme::TEXT_STRONG).flex_none());
    if app.dirty {
        content = content.child(theme::label("unsaved", text::SMALL, theme::TEXT_DIM).flex_none());
    }
    let content = content
        .child(icon("new", glyph::FILE_PLUS, None, "New project   Ctrl+N", true, cx, Action::New).ml(px(12.0)))
        .child(icon("open", glyph::FOLDER_OPEN, None, "Open project   Ctrl+O", true, cx, Action::Open))
        .child(icon("save", glyph::FLOPPY_DISK, None, "Save project   Ctrl+S", true, cx, Action::Save))
        .child(gap(2.0))
        .child(icon("import", glyph::IMPORT, None, "Import audio files   Ctrl+I", true, cx, Action::Import))
        .child(icon("export", glyph::EXPORT, None, "Export the mix   Ctrl+E", any, cx, Action::Export(Target::Mix)))
        .child(gap(2.0))
        .child(icon("undo", glyph::UNDO, None, "Undo   Ctrl+Z", app.can_undo(), cx, Action::Undo))
        .child(icon("redo", glyph::REDO, None, "Redo   Ctrl+Y", app.can_redo(), cx, Action::Redo))
        .child(div().flex_1().min_w_0())
        .children(level(app))
        .child(microphone(app, cx).inspect_as("microphone"));
    div()
        .flex_none()
        .h(px(TITLE_HEIGHT + 1.0))
        .border_b_1()
        .border_color(theme::LINE)
        .child(kit::title_bar(content, &app.ui.title_bar, window))
        .into_any_element()
}

pub fn recording_device(app: &App) -> Option<String> {
    let device = app.recording.as_ref()?.live.device.lock().unwrap().clone();
    (!device.is_empty()).then_some(device)
}

fn level(app: &App) -> Option<AnyElement> {
    let r = app.recording.as_ref()?;
    let level = r.live.take_level();
    let color = if level > 0.98 { theme::RECORD } else { theme::GOOD };
    let bar = div()
        .flex_none()
        .w(px(METER))
        .opacity(app.phase.live)
        .child(meter(level.clamp(0.0, 1.0), color))
        .inspect_as("level meter");
    Some(bar.into_any_element())
}

fn microphone(app: &App, cx: &mut Context<App>) -> Stateful<gpui::Div> {
    let ranked = app.settings.priority.iter().find(|m| m.enabled && app.mics.iter().any(|p| p.id == m.id));
    let (name, color) = match (recording_device(app), ranked) {
        (Some(name), _) => (name, theme::RECORD_TEXT),
        (None, Some(mic)) => (mic.name.clone(), theme::TEXT),
        (None, None) => ("No microphone".to_string(), theme::TEXT_DIM),
    };
    let name = SharedString::from(name);
    labelled(button("microphone", SharedString::default(), true), format!("Microphones: {name}"))
        .flex_shrink(1.0)
        .min_w(px(MIC_MIN))
        .max_w(px(MIC_MAX))
        .child(icons::glyph(glyph::MICROPHONE, text::BODY, color, cx))
        .child(div().ml(px(8.0)).min_w_0().truncate().text_color(color).child(name))
        .tooltip(tip("Microphones and their order"))
        .on_click(cx.listener(|app, _: &ClickEvent, window, cx| {
            app.apply(Action::Mics, window, cx);
            cx.notify();
        }))
}

pub fn mic_state(app: &App, mic: &crate::devices::Mic) -> (Rgba, &'static str) {
    let present = app.mics.iter().any(|m| m.id == mic.id);
    let in_use = recording_device(app).as_deref() == Some(mic.name.as_str());
    match (in_use, present) {
        (true, _) => (theme::RECORD_TEXT, "recording"),
        (false, true) if mic.enabled => (theme::TEXT, "connected"),
        (false, true) => (theme::TEXT_DIM, "connected"),
        (false, false) => (theme::TEXT_DIM, "not connected"),
    }
}

pub fn status(app: &App) -> AnyElement {
    let n = app.project.tracks.len();
    let tracks = if n == 1 { "1 track".to_string() } else { format!("{n} tracks") };
    let summary = format!("{tracks}, {}", theme::clock(app.project.end()));
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .h(px(STATUS_ROW + 2.0 * STATUS_PAD_Y))
        .px(px(STATUS_PAD_X))
        .bg(theme::PANEL)
        .border_t_1()
        .border_color(theme::LINE)
        .text_color(theme::TEXT_DIM)
        .whitespace_nowrap()
        .child(div().min_w_0().truncate().child(app.status.clone()))
        .child(div().flex_none().child(summary))
        .inspect_as("status bar")
        .into_any_element()
}
