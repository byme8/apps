use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

use gpui::{
    Along, App, Axis, Bounds, Corners, CursorStyle, DispatchPhase, Element, ElementId,
    GlobalElementId, Hitbox, HitboxBehavior, LayoutId, MouseButton, MouseDownEvent, MouseExitEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, ScrollEvent, Style, Task, Window, fill, px, relative,
};

use crate::motion::ease;
use crate::scrollbar::{
    FADE, Geometry, HOLD, REPEAT_DELAY, REPEAT_INTERVAL, ScrollSource, THUMB_WIDTH,
    THUMB_WIDTH_EXPANDED, TRACK_WIDTH, is_quiet,
};
use crate::theme::{fills, palette, tint};

pub(crate) struct Bar<S> {
    pub source: S,
    pub axis: Axis,
    pub end_cut: f32,
    pub persistent: bool,
}

#[derive(Default)]
struct Memory {
    persistent: bool,
    offset: f32,
    max: f32,
    geometry: Option<Geometry>,
    active: Option<Instant>,
    expanded: bool,
    exited: bool,
    blocking: bool,
    full: bool,
    grab: Option<f32>,
    drag: Option<DragGuard>,
    pointer: Option<f32>,
    repeat: Option<Task<()>>,
    hide: Option<Task<()>>,
    armed: bool,
}

struct DragGuard(Box<dyn Fn()>);

impl Drop for DragGuard {
    fn drop(&mut self) {
        (self.0)();
    }
}

type Shared = Rc<RefCell<Memory>>;

pub(crate) struct Layout {
    memory: Shared,
    geometry: Geometry,
    area: Hitbox,
    strip: Hitbox,
}

impl<S: ScrollSource> Element for Bar<S> {
    type RequestLayoutState = ();
    type PrepaintState = Option<Layout>;

    fn id(&self) -> Option<ElementId> {
        Some("bar".into())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = relative(1.).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        _: &mut App,
    ) -> Option<Layout> {
        let memory = window.with_element_state(id?, |m: Option<Shared>, _| {
            let m = m.unwrap_or_default();
            (m.clone(), m)
        });
        let offset = f32::from(self.source.offset().along(self.axis));
        let max = f32::from(self.source.max_offset().along(self.axis));
        let mut m = memory.borrow_mut();
        if offset != m.offset && max == m.max && !is_quiet(&self.source) {
            m.active = Some(Instant::now());
        }
        m.offset = offset;
        m.max = max;
        m.persistent = self.persistent;
        if max <= 0.0 {
            m.geometry = None;
            return None;
        }
        let geometry = Geometry::new(bounds, self.axis, offset, max, self.end_cut);
        m.geometry = Some(geometry);
        m.blocking = alpha(&m) > 0.0;
        let behavior = if m.blocking {
            HitboxBehavior::BlockMouseExceptScroll
        } else {
            HitboxBehavior::Normal
        };
        drop(m);
        Some(Layout {
            area: window.insert_hitbox(bounds, HitboxBehavior::Normal),
            strip: window.insert_hitbox(geometry.hit_strip(), behavior),
            memory,
            geometry,
        })
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        layout: &mut Option<Layout>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(Layout {
            memory,
            geometry,
            area,
            strip,
        }) = layout.take()
        else {
            return;
        };
        {
            let mut m = memory.borrow_mut();
            m.expanded = (!m.exited && strip.is_hovered(window)) || m.grab.is_some();
        }
        let alpha = visibility(&memory, window, cx);
        if alpha > 0.0 {
            draw(&geometry, &memory.borrow(), alpha, window);
            window.set_cursor_style(CursorStyle::Arrow, &strip);
        }
        listen(&memory, geometry, strip, area, self.source.clone(), window);
    }
}

fn alpha(m: &Memory) -> f32 {
    if m.expanded || m.persistent {
        return 1.0;
    }
    match m.active.map(|a| a.elapsed().as_secs_f64()) {
        Some(idle) if idle < HOLD => 1.0,
        Some(idle) if idle < HOLD + FADE => 1.0 - ease(idle - HOLD, FADE),
        _ => 0.0,
    }
}

fn visibility(memory: &Shared, window: &mut Window, cx: &App) -> f32 {
    let (alpha, arm, blocking) = {
        let m = memory.borrow();
        let alpha = alpha(&m);
        let arm = alpha >= 1.0 && !m.expanded && !m.armed && !m.persistent;
        (alpha, arm, m.blocking)
    };
    if (alpha > 0.0 && alpha < 1.0) || (alpha > 0.0) != blocking {
        window.request_animation_frame();
    }
    let hide = arm.then(|| hide_timer(Rc::downgrade(memory), window, cx));
    let mut m = memory.borrow_mut();
    if let Some(task) = hide {
        m.hide = Some(task);
        m.armed = true;
    }
    m.full = alpha >= 1.0;
    alpha
}

fn hide_timer(memory: Weak<RefCell<Memory>>, window: &Window, cx: &App) -> Task<()> {
    let executor = cx.background_executor().clone();
    window.spawn(cx, async move |cx| {
        loop {
            let Some(shared) = memory.upgrade() else {
                return;
            };
            let due = shared
                .borrow()
                .active
                .map(|a| a + Duration::from_secs_f64(HOLD));
            let wait = due.map_or(Duration::ZERO, |d| {
                d.saturating_duration_since(Instant::now())
            });
            if wait.is_zero() {
                shared.borrow_mut().armed = false;
                break;
            }
            drop(shared);
            executor.timer(wait).await;
        }
        let _ = cx.update(|window, _| window.refresh());
    })
}

fn repeat_timer<S: ScrollSource>(
    memory: Weak<RefCell<Memory>>,
    source: S,
    window: &Window,
    cx: &App,
) -> Task<()> {
    let executor = cx.background_executor().clone();
    window.spawn(cx, async move |cx| {
        let mut wait = REPEAT_DELAY;
        loop {
            executor.timer(Duration::from_secs_f64(wait)).await;
            wait = REPEAT_INTERVAL;
            let Some(shared) = memory.upgrade() else {
                return;
            };
            {
                let mut m = shared.borrow_mut();
                let (Some(g), Some(at)) = (m.geometry, m.pointer) else {
                    return;
                };
                if !page(&source, &g, at) {
                    return;
                }
                m.active = Some(Instant::now());
            }
            if cx.update(|window, _| window.refresh()).is_err() {
                return;
            }
        }
    })
}

fn page<S: ScrollSource>(source: &S, g: &Geometry, at: f32) -> bool {
    let step = if at < g.thumb {
        g.view
    } else if at >= g.thumb + g.thumb_len {
        -g.view
    } else {
        return false;
    };
    let current = source.offset();
    let now = f32::from(current.along(g.axis));
    let next = (now + step).clamp(-g.max, 0.0);
    if next == now {
        return false;
    }
    source.set_offset(current.apply_along(g.axis, |_| px(next)));
    true
}

fn draw(g: &Geometry, m: &Memory, alpha: f32, window: &mut Window) {
    let p = palette();
    let (width, strength) = match (m.grab.is_some(), m.expanded) {
        (true, _) => (THUMB_WIDTH_EXPANDED, 1.0),
        (false, true) => (THUMB_WIDTH_EXPANDED, 0.70),
        (false, false) => (THUMB_WIDTH, 0.45),
    };
    let color = tint(p.line_strong, strength * alpha);
    if m.expanded {
        window.paint_quad(
            fill(g.strip(), tint(p.panel, fills().scrollbar_track * alpha))
                .corner_radii(Corners::all(px(TRACK_WIDTH / 2.0))),
        );
    }
    window.paint_quad(fill(g.thumb_rect(width), color).corner_radii(Corners::all(px(width / 2.0))));
}

fn end_grab(m: &mut Memory, window: &mut Window) {
    m.grab = None;
    m.drag = None;
    m.active = Some(Instant::now());
    window.refresh();
}

fn listen<S: ScrollSource>(
    memory: &Shared,
    g: Geometry,
    strip: Hitbox,
    area: Hitbox,
    source: S,
    window: &mut Window,
) {
    window.on_mouse_event({
        let (memory, source, strip) = (memory.clone(), source.clone(), strip.clone());
        move |e: &MouseDownEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble
                || e.button != MouseButton::Left
                || !strip.is_hovered(window)
                || !memory.borrow().blocking
            {
                return;
            }
            let at = g.along(e.position);
            let on_thumb = (g.thumb..g.thumb + g.thumb_len).contains(&at);
            memory.borrow_mut().drag = None;
            let drag = on_thumb.then(|| {
                source.drag_started();
                let source = source.clone();
                DragGuard(Box::new(move || source.drag_ended()))
            });
            if !on_thumb {
                page(&source, &g, at);
            }
            let repeat = (!on_thumb)
                .then(|| repeat_timer(Rc::downgrade(&memory), source.clone(), window, cx));
            let mut m = memory.borrow_mut();
            m.grab = on_thumb.then_some(at - g.thumb);
            m.drag = drag;
            m.pointer = (!on_thumb).then_some(at);
            m.repeat = repeat;
            m.active = Some(Instant::now());
            window.refresh();
            cx.stop_propagation();
        }
    });
    window.on_mouse_event({
        let (memory, source, area) = (memory.clone(), source.clone(), area.clone());
        move |e: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture {
                return;
            }
            let mut m = memory.borrow_mut();
            m.exited = false;
            if let Some(grab) = m.grab {
                if !e.dragging() {
                    end_grab(&mut m, window);
                    return;
                }
                let current = source.offset();
                let along = g.offset_for_thumb_at(g.along(e.position) - grab);
                source.set_offset(current.apply_along(g.axis, |_| px(along)));
                m.active = Some(Instant::now());
                window.refresh();
                cx.stop_propagation();
                return;
            }
            if m.repeat.is_some() {
                if e.dragging() {
                    m.pointer = Some(g.along(e.position));
                } else {
                    m.repeat = None;
                    m.pointer = None;
                }
            }
            let inside = area.is_hovered(window);
            let expanded = strip.is_hovered(window);
            if inside {
                m.active = Some(Instant::now());
            }
            if expanded != m.expanded {
                m.active = Some(Instant::now());
                window.refresh();
            } else if inside && !m.full {
                window.refresh();
            }
        }
    });
    window.on_mouse_event({
        let (memory, area) = (memory.clone(), area.clone());
        move |_: &ScrollEvent, phase, window, _| {
            if phase == DispatchPhase::Capture && area.is_hovered(window) {
                memory.borrow_mut().active = Some(Instant::now());
                window.refresh();
            }
        }
    });
    window.on_mouse_event({
        let memory = memory.clone();
        move |_: &MouseExitEvent, _, window, _| {
            let mut m = memory.borrow_mut();
            if !m.exited && m.grab.is_none() {
                if m.expanded {
                    m.active = Some(Instant::now());
                }
                m.exited = true;
                window.refresh();
            }
        }
    });
    window.on_mouse_event({
        let memory = memory.clone();
        move |e: &MouseUpEvent, phase, window, _| {
            if phase != DispatchPhase::Capture || e.button != MouseButton::Left {
                return;
            }
            let mut m = memory.borrow_mut();
            m.repeat = None;
            m.pointer = None;
            if m.grab.is_some() {
                end_grab(&mut m, window);
            }
        }
    });
}
