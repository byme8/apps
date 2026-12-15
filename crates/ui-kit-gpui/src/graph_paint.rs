use gpui::{
    App, BorderStyle, Bounds, ContentMask, DispatchPhase, Entity, Hsla, MouseMoveEvent,
    PathBuilder, Pixels, Point, Rgba, Window, fill, point, px, quad, size, transparent_black,
};

use crate::graph::{GRAPH_COLUMNS, GRAPH_ROWS, Plot};
use crate::inspect;
use crate::theme::{fills, palette, radius, tint};

pub(crate) struct Scene {
    pub plot: Plot,
    pub grid: bool,
    pub rule: Option<f64>,
    pub hover: Option<Entity<Option<f32>>>,
}

pub(crate) fn at(bounds: Bounds<Pixels>, plot: &Plot, t: f64, v: f64) -> Point<Pixels> {
    let w = f32::from(bounds.size.width);
    let h = f32::from(bounds.size.height);
    let x = w - ((plot.now - t) / plot.window) as f32 * w;
    let y = h - (v / plot.top).clamp(0.0, 1.0) as f32 * h;
    point(bounds.origin.x + px(x), bounds.origin.y + px(y))
}

fn line(
    bounds: Bounds<Pixels>,
    plot: &Plot,
    points: &[(f64, f64)],
    color: Rgba,
    window: &mut Window,
) {
    if points.len() < 2 {
        return;
    }
    let mut path = PathBuilder::stroke(px(1.0));
    for (i, &(t, v)) in points.iter().enumerate() {
        let p = at(bounds, plot, t, v);
        if i == 0 {
            path.move_to(p);
        } else {
            path.line_to(p);
        }
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

fn area(
    bounds: Bounds<Pixels>,
    plot: &Plot,
    points: &[(f64, f64)],
    color: Rgba,
    window: &mut Window,
) {
    let (Some(&(first, _)), Some(&(last, _))) = (points.first(), points.last()) else {
        return;
    };
    if points.len() < 2 {
        return;
    }
    let mut path = PathBuilder::fill();
    path.move_to(at(bounds, plot, first, 0.0));
    for &(t, v) in points {
        path.line_to(at(bounds, plot, t, v));
    }
    path.line_to(at(bounds, plot, last, 0.0));
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

pub(crate) fn grid(bounds: Bounds<Pixels>, color: Rgba, window: &mut Window) {
    let (w, h) = (bounds.size.width, bounds.size.height);
    for i in 1..GRAPH_COLUMNS {
        let x = bounds.origin.x + w * (i as f32 / GRAPH_COLUMNS as f32);
        window.paint_quad(fill(
            Bounds::new(point(x, bounds.origin.y), size(px(1.0), h)),
            color,
        ));
    }
    for j in 1..GRAPH_ROWS {
        let y = bounds.origin.y + h * (j as f32 / GRAPH_ROWS as f32);
        window.paint_quad(fill(
            Bounds::new(point(bounds.origin.x, y), size(w, px(1.0))),
            color,
        ));
    }
}

pub(crate) fn paint(bounds: Bounds<Pixels>, scene: Scene, window: &mut Window, cx: &mut App) {
    let p = palette();
    let inner = Bounds::new(
        point(bounds.origin.x + px(1.0), bounds.origin.y + px(1.0)),
        size(bounds.size.width - px(2.0), bounds.size.height - px(2.0)),
    );
    window.with_content_mask(Some(ContentMask { bounds: inner }), |window| {
        if scene.grid {
            grid(bounds, p.line, window);
        }
        let plot = &scene.plot;
        if let Some(first) = plot.series.first() {
            area(
                inner,
                plot,
                &first.points,
                tint(p.accent, fills().graph_fill),
                window,
            );
            line(inner, plot, &first.points, p.accent, window);
        }
        if let Some(second) = plot.series.get(1) {
            line(inner, plot, &second.points, p.text, window);
        }
        if let Some(t) = scene.rule {
            let x = at(inner, plot, t, 0.0).x;
            let rule = Bounds::new(point(x, inner.origin.y), size(px(1.0), inner.size.height));
            window.paint_quad(fill(rule, p.line_strong));
        }
    });
    window.paint_quad(quad(
        bounds,
        px(radius::ROW),
        transparent_black(),
        px(1.0),
        Hsla::from(p.line),
        BorderStyle::default(),
    ));
    inspect::mark(window, cx, "history graph", bounds);
    let Some(hover) = scene.hover else {
        return;
    };
    window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
        if phase != DispatchPhase::Bubble {
            return;
        }
        let next = bounds.contains(&e.position).then(|| {
            (f32::from(e.position.x - inner.origin.x) / f32::from(inner.size.width)).clamp(0.0, 1.0)
        });
        if *hover.read(cx) != next {
            hover.update(cx, |h, cx| {
                *h = next;
                cx.notify();
            });
        }
    });
}
