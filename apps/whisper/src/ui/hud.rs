use std::time::Instant;

use gpui::{
    App, AppContext, Bounds, Context, Entity, IntoElement, ParentElement, Pixels, Render,
    SharedString, Styled, Subscription, Window, WindowBackgroundAppearance, WindowBounds,
    WindowHandle, WindowKind, WindowOptions, div, font, prelude::*, px, size,
};
use ui_kit_gpui::glyph;
use ui_kit_gpui::spinner::spinner;
use ui_kit_gpui::theme::{MEDIUM, STRONG, fonts, palette, radius, text, tint};

use crate::model::AppModel;
use crate::session::SessionState;
use crate::ui::recovery;

mod placement;
pub use placement::place;

const PAD_X: f32 = 14.0;
const PAD_Y: f32 = 10.0;
const GAP: f32 = 10.0;
const MIN_WIDTH: f32 = 120.0;
const MAX_WIDTH: f32 = 320.0;
const MARK: f32 = 14.0;
const PANEL: (f32, f32) = (400.0, 220.0);
const BARS: usize = 14;
const BAR_WIDTH: f32 = 3.0;
const BAR_GAP: f32 = 2.0;
const BAR_MIN: f32 = 6.0;
const BAR_RISE: f32 = 10.0;
const LEVEL_GAIN: f32 = 4.0;
const TEXT_SLACK: f32 = 6.0;

pub struct Hud {
    model: Entity<AppModel>,
    started: Instant,
    _observer: Subscription,
}

impl Hud {
    pub fn new(model: Entity<AppModel>, _window: &mut Window, cx: &mut Context<Self>) -> Self {
        let observer = cx.observe(&model, |_, _, cx| cx.notify());
        Hud {
            model,
            started: Instant::now(),
            _observer: observer,
        }
    }
}

fn message(session: &SessionState) -> Option<String> {
    match session {
        SessionState::Transcribing { .. } => Some("Transcribing...".to_owned()),
        SessionState::Delivering => Some("Pasting...".to_owned()),
        SessionState::NothingHeard => Some("Nothing heard".to_owned()),
        SessionState::Failed(failure) => Some(failure.message()),
        _ => None,
    }
}

fn has_mark(session: &SessionState) -> bool {
    matches!(
        session,
        SessionState::Transcribing { .. } | SessionState::Delivering | SessionState::Failed(_)
    )
}

fn level_bars(level: f32) -> gpui::Div {
    let p = palette();
    let lit = (level * LEVEL_GAIN).sqrt().min(1.0);
    let middle = (BARS - 1) as f32 / 2.0;
    let mut bars = div().flex().flex_none().items_center().gap(px(BAR_GAP));
    for index in 0..BARS {
        let threshold = index as f32 / BARS as f32;
        let distance = (index as f32 - middle).abs() / middle;
        let colour = if lit > threshold {
            p.accent
        } else {
            tint(p.text_dim, 0.22)
        };
        bars = bars.child(
            div()
                .w(px(BAR_WIDTH))
                .h(px(BAR_MIN + (1.0 - distance) * BAR_RISE))
                .rounded(px(1.0))
                .bg(colour),
        );
    }
    bars
}

fn text_width(label: &str, weight: gpui::FontWeight, cx: &App) -> f32 {
    let system = cx.text_system();
    let mut face = font(fonts(cx).body.clone());
    face.weight = weight;
    let id = system.resolve_font(&face);
    label
        .chars()
        .filter_map(|ch| system.advance(id, px(text::SMALL), ch).ok())
        .map(|s| f32::from(s.width))
        .sum()
}

pub fn content_size(session: &SessionState, cx: &App) -> Option<(f32, f32)> {
    let single = PAD_Y * 2.0 + text::LINE_SMALL;
    match session {
        SessionState::Idle | SessionState::Paused => None,
        SessionState::Recovery { .. } => Some(PANEL),
        SessionState::Recording { language } => {
            let bars = BARS as f32 * BAR_WIDTH + (BARS - 1) as f32 * BAR_GAP;
            let width =
                PAD_X * 2.0 + text_width(&language.code().to_uppercase(), STRONG, cx) + GAP + bars;
            Some((width.ceil().clamp(MIN_WIDTH, MAX_WIDTH), single))
        }
        other => {
            let label = message(other).unwrap_or_default();
            let mark = if has_mark(other) { MARK + GAP } else { 0.0 };
            let width = PAD_X * 2.0 + mark + text_width(&label, MEDIUM, cx) + TEXT_SLACK;
            let height = if width > MAX_WIDTH {
                single + text::LINE_SMALL
            } else {
                single
            };
            Some((width.ceil().clamp(MIN_WIDTH, MAX_WIDTH), height))
        }
    }
}

impl Render for Hud {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = palette();
        let model = self.model.read(cx);
        let (session, level) = (model.session.clone(), model.level);
        let surface = div()
            .size_full()
            .rounded(px(radius::FIELD))
            .border_1()
            .border_color(p.line)
            .bg(p.panel)
            .font_family(fonts(cx).body.clone())
            .text_size(px(text::SMALL))
            .line_height(px(text::LINE_SMALL))
            .text_color(p.text);
        if let SessionState::Recovery { text, reason } = &session {
            return surface
                .p(px(PAD_X))
                .child(recovery::panel(text, reason, &self.model, cx));
        }
        let row = div()
            .size_full()
            .flex()
            .items_center()
            .gap(px(GAP))
            .px(px(PAD_X))
            .py(px(PAD_Y));
        let row = match &session {
            SessionState::Recording { language } => row
                .child(
                    div()
                        .font_weight(STRONG)
                        .text_color(p.text_dim)
                        .child(language.code().to_uppercase()),
                )
                .child(level_bars(level)),
            SessionState::Failed(_) => row.child(
                div()
                    .flex_none()
                    .font_family(fonts(cx).icons.clone())
                    .text_size(px(MARK))
                    .text_color(p.danger_text)
                    .child(glyph::WARNING.to_string()),
            ),
            SessionState::NothingHeard => row.text_color(p.text_dim),
            _ => {
                window.request_animation_frame();
                row.child(spinner(
                    self.started.elapsed().as_secs_f64(),
                    MARK,
                    p.text_dim,
                ))
            }
        };
        let wraps = matches!(session, SessionState::Failed(_));
        let label = message(&session).map(|m| {
            let label = div().flex_1().min_w_0().font_weight(MEDIUM);
            let label = if wraps {
                label.line_clamp(2)
            } else {
                label.whitespace_nowrap().truncate()
            };
            label.child(SharedString::from(m))
        });
        surface.child(row.children(label))
    }
}

pub fn open(
    model: Entity<AppModel>,
    bounds: Bounds<Pixels>,
    cx: &mut App,
) -> Option<WindowHandle<Hud>> {
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: None,
        kind: WindowKind::PopUp,
        focus: false,
        show: true,
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        window_background: WindowBackgroundAppearance::Transparent,
        ..Default::default()
    };
    cx.open_window(options, |window, cx| {
        cx.new(|cx| Hud::new(model, window, cx))
    })
    .ok()
}

struct Shown {
    bounds: Bounds<Pixels>,
    handle: WindowHandle<Hud>,
}

pub fn install(model: Entity<AppModel>, cx: &mut App) {
    let mut shown: Option<Shown> = None;
    let mut sync = move |model: Entity<AppModel>, cx: &mut App| {
        let wanted = content_size(&model.read(cx).session, cx).map(|(w, h)| size(px(w), px(h)));
        if shown.as_ref().map(|s| s.bounds.size) == wanted {
            return;
        }
        let anchor = shown.as_ref().map(|s| s.bounds.origin);
        if let Some(previous) = shown.take() {
            let _ = previous
                .handle
                .update(cx, |_, window, _| window.remove_window());
        }
        let Some(content) = wanted else { return };
        let origin = place(anchor, content, cx);
        let bounds = Bounds::new(origin, content);
        shown = open(model, bounds, cx).map(|handle| Shown { bounds, handle });
    };
    sync(model.clone(), cx);
    cx.observe(&model, move |model, cx| sync(model, cx))
        .detach();
}
