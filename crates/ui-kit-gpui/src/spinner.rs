use std::f32::consts::TAU;

use gpui::{IntoElement, PathBuilder, Rgba, Styled, canvas, point, px};

pub fn spinner(now: f64, size: f32, color: Rgba) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let center = bounds.center();
            let radius = size / 2.0 - 1.0;
            let start = (now as f32 * TAU) % TAU;
            let sweep = 240f32.to_radians() * (now as f32).sin();
            let steps = 24;
            let mut path = PathBuilder::stroke(px(2.0));
            for i in 0..=steps {
                let a = start + sweep * i as f32 / steps as f32;
                let at = point(
                    center.x + px(radius * a.cos()),
                    center.y + px(radius * a.sin()),
                );
                if i == 0 {
                    path.move_to(at);
                } else {
                    path.line_to(at);
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size(px(size))
    .flex_none()
}
