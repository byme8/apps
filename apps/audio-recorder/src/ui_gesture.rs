use gpui::{
    AnyElement, Context, CursorStyle, DispatchPhase, Modifiers, MouseButton, MouseMoveEvent,
    MouseUpEvent, Window, canvas, prelude::*,
};

use crate::app::{Action, App};
use crate::ui_nav::{self, clamp_view, pan, snap, snap_points, snap_to, t_at};

const DRAG_THRESHOLD: f32 = 3.0;

#[derive(Clone, Copy)]
pub enum Gesture {
    Select {
        track: u64,
        at: f64,
        anchor: f64,
        press: f32,
        dragging: bool,
    },
    Move {
        track: u64,
        at: f64,
        grab: f64,
        press: f32,
        dragging: bool,
    },
    Pan {
        last: f32,
    },
    Ruler {
        press: f32,
        last: f32,
        dragging: bool,
    },
    Bar {
        press: f32,
        last: f32,
        dragging: bool,
    },
}

impl App {
    pub fn press_wave(&mut self, track: u64, x: f32, alt: bool, on_strip: bool) {
        let at = t_at(self, x);
        self.ui.gesture = Some(if on_strip {
            let offset = self.project.track(track).map_or(0.0, |t| t.offset);
            Gesture::Move {
                track,
                at,
                grab: at - offset,
                press: x,
                dragging: false,
            }
        } else {
            let points = snap_points(self, None);
            let anchor = snap_to(self, alt, at, &points).unwrap_or(at);
            Gesture::Select {
                track,
                at,
                anchor,
                press: x,
                dragging: false,
            }
        });
    }

    fn gesture_move(&mut self, x: f32, modifiers: Modifiers) {
        let Some(mut gesture) = self.ui.gesture else {
            return;
        };
        self.snap_guide = None;
        let alt = modifiers.alt;
        let t = t_at(self, x);
        match &mut gesture {
            Gesture::Select {
                track,
                anchor,
                press,
                dragging,
                ..
            } => {
                if !*dragging && (x - *press).abs() >= DRAG_THRESHOLD {
                    *dragging = true;
                    self.selected = Some(*track);
                }
                if *dragging && (*anchor - t).abs() > self.view.per_px {
                    let points = snap_points(self, None);
                    let t = snap(self, alt, t, &points);
                    self.selection = Some((anchor.min(t), anchor.max(t)));
                }
            }
            Gesture::Move {
                track,
                grab,
                press,
                dragging,
                ..
            } => {
                if !*dragging && (x - *press).abs() >= DRAG_THRESHOLD {
                    *dragging = true;
                    self.selected = Some(*track);
                    self.begin_edit();
                }
                if *dragging {
                    self.move_clip(*track, t - *grab, alt);
                }
            }
            Gesture::Pan { last } => {
                pan(self, (x - *last) as f64);
                *last = x;
            }
            Gesture::Ruler {
                press,
                last,
                dragging,
            } => {
                *dragging |= (x - *press).abs() >= DRAG_THRESHOLD;
                if *dragging {
                    pan(self, (x - *last) as f64);
                }
                *last = x;
            }
            Gesture::Bar {
                press,
                last,
                dragging,
            } => {
                *dragging |= (x - *press).abs() >= DRAG_THRESHOLD;
                if *dragging {
                    let t = ui_nav::thumb(self);
                    self.view.start += (x - *last) as f64 / t.travel as f64 * t.max_start;
                    self.view.fit = false;
                }
                *last = x;
            }
        }
        self.ui.gesture = Some(gesture);
        clamp_view(self);
    }

    fn move_clip(&mut self, id: u64, from: f64, alt: bool) {
        let Some(len) = self.project.track(id).map(|t| t.seconds()) else {
            return;
        };
        let points = snap_points(self, Some(id));
        let from = from.max(0.0);
        let by_start = snap_to(self, alt, from, &points).map(|p| p - from);
        let by_end = snap_to(self, alt, from + len, &points).map(|p| p - (from + len));
        let shift = match (by_start, by_end) {
            (Some(a), Some(b)) => Some(if a.abs() <= b.abs() { a } else { b }),
            (a, b) => a.or(b),
        };
        let offset = (from + shift.unwrap_or(0.0)).max(0.0);
        if let Some(s) = shift {
            self.snap_guide = Some(if by_start == Some(s) {
                offset
            } else {
                offset + len
            });
        }
        if let Some(tr) = self.project.track_mut(id) {
            tr.offset = offset;
        }
    }

    fn gesture_up(&mut self, x: f32, window: &mut Window, cx: &mut Context<Self>) {
        let Some(gesture) = self.ui.gesture.take() else {
            return;
        };
        self.snap_guide = None;
        match gesture {
            Gesture::Select {
                track,
                at,
                dragging: false,
                ..
            }
            | Gesture::Move {
                track,
                at,
                dragging: false,
                ..
            } => {
                self.apply(Action::Select(track), window, cx);
                self.cursor = at;
                self.selection = None;
                if self.play_position().is_some() {
                    self.apply(Action::PlayFrom(at), window, cx);
                }
            }
            Gesture::Move { dragging: true, .. } => self.end_edit(),
            Gesture::Ruler {
                dragging: false, ..
            } => self.cursor = t_at(self, x),
            Gesture::Bar {
                dragging: false, ..
            } => {
                let t = ui_nav::thumb(self);
                let local = x - ui_nav::wave_left(self);
                self.view.start = ((local - t.width / 2.0) / t.travel) as f64 * t.max_start;
                self.view.fit = false;
                clamp_view(self);
            }
            _ => {}
        }
    }
}

pub fn tracker(app: &App, cx: &mut Context<App>) -> Option<AnyElement> {
    let gesture = app.ui.gesture?;
    let grabbing = matches!(
        gesture,
        Gesture::Pan { .. } | Gesture::Ruler { dragging: true, .. }
    );
    let button = if matches!(gesture, Gesture::Pan { .. }) {
        MouseButton::Middle
    } else {
        MouseButton::Left
    };
    let this = cx.entity();
    let tracker = canvas(
        |_, _, _| (),
        move |_, (), window, _| {
            if grabbing {
                window.set_window_cursor_style(CursorStyle::ClosedHand);
            }
            let moved = this.clone();
            window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                if phase == DispatchPhase::Bubble {
                    moved.update(cx, |app, cx| {
                        app.gesture_move(f32::from(e.position.x), e.modifiers);
                        cx.notify();
                    });
                }
            });
            let released = this.clone();
            window.on_mouse_event(move |e: &MouseUpEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble && e.button == button {
                    released.update(cx, |app, cx| {
                        app.gesture_up(f32::from(e.position.x), window, cx);
                        cx.notify();
                    });
                }
            });
        },
    )
    .absolute()
    .size_0();
    Some(tracker.into_any_element())
}
