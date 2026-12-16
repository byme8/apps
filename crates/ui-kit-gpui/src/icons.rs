use gpui::{
    App, BorderStyle, Bounds, Canvas, Div, ParentElement, PathBuilder, Pixels, Point, Rgba,
    SharedString, Styled, Window, canvas, div, point, px, quad, size, transparent_black,
};

use crate::theme::{self, palette, radius, stroke};

pub const ICON_BOX: f32 = 16.0;
pub const LEAD_GAP: f32 = 6.0;

pub fn picture(image: std::sync::Arc<gpui::Image>) -> gpui::Img {
    gpui::img(image).flex_none().size(px(ICON_BOX))
}

pub fn led(lead: impl gpui::IntoElement, content: impl gpui::IntoElement) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(LEAD_GAP))
        .child(lead)
        .child(content)
}

pub fn glyph(code: char, size: f32, color: Rgba, cx: &App) -> Div {
    div()
        .flex_none()
        .font_family(theme::fonts(cx).icons.clone())
        .text_size(px(size))
        .line_height(px(size))
        .text_color(color)
        .child(SharedString::from(code.to_string()))
}

fn icon(paint: impl 'static + FnOnce(Point<Pixels>, &mut Window)) -> Canvas<()> {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| paint(bounds.center(), window),
    )
    .size(px(ICON_BOX))
    .flex_none()
}

fn rect(center: Point<Pixels>, dx: f32, dy: f32, w: f32, h: f32) -> Bounds<Pixels> {
    Bounds::new(
        point(center.x + px(dx - w / 2.0), center.y + px(dy - h / 2.0)),
        size(px(w), px(h)),
    )
}

fn fill_rect(window: &mut Window, bounds: Bounds<Pixels>, radius: f32, color: Rgba) {
    window.paint_quad(quad(
        bounds,
        px(radius),
        color,
        px(0.0),
        transparent_black(),
        BorderStyle::default(),
    ));
}

fn polyline(
    window: &mut Window,
    center: Point<Pixels>,
    points: &[(f32, f32)],
    closed: bool,
    width: f32,
    color: Rgba,
) {
    let mut path = PathBuilder::stroke(px(width));
    for (i, &(x, y)) in points.iter().enumerate() {
        let at = point(center.x + px(x), center.y + px(y));
        if i == 0 {
            path.move_to(at);
        } else {
            path.line_to(at);
        }
    }
    if closed {
        path.close();
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

pub fn folder() -> Canvas<()> {
    icon(|c, window| {
        let body = rect(c, 0.0, 1.5, 14.0, 9.0);
        let tab = Bounds::new(
            point(body.origin.x, body.origin.y - px(3.0)),
            size(px(6.5), px(4.0)),
        );
        fill_rect(window, tab, 1.5, palette().icon);
        fill_rect(window, body, 1.5, palette().icon);
    })
}

pub fn file() -> Canvas<()> {
    icon(|c, window| {
        let (l, t, r, b, fold) = (-5.0, -6.5, 5.0, 6.5, 3.5);
        let outline = [(l, t), (r - fold, t), (r, t + fold), (r, b), (l, b)];
        polyline(window, c, &outline, true, stroke::ICON, palette().icon_dim);
    })
}

pub fn paint_tick(window: &mut Window, center: Point<Pixels>, color: Rgba) {
    let tick = [(-3.5, 0.0), (-1.0, 2.5), (3.5, -2.5)];
    polyline(window, center, &tick, false, stroke::MARK, color);
}

pub fn check_badge(fill: Rgba) -> Canvas<()> {
    icon(move |c, window| {
        fill_rect(window, rect(c, 0.0, 0.0, 13.0, 13.0), radius::MARK, fill);
        paint_tick(window, c, palette().on_fill);
    })
}

pub fn chevron(color: Rgba) -> Canvas<()> {
    icon(move |c, window| {
        polyline(
            window,
            c,
            &[(-2.0, -4.0), (2.0, 0.0), (-2.0, 4.0)],
            false,
            stroke::ICON,
            color,
        );
    })
}

pub fn chevron_down(color: Rgba) -> Canvas<()> {
    icon(move |c, window| {
        polyline(
            window,
            c,
            &[(-4.0, -2.0), (0.0, 2.0), (4.0, -2.0)],
            false,
            stroke::ICON,
            color,
        );
    })
}

pub fn check(color: Rgba) -> Canvas<()> {
    icon(move |c, window| {
        polyline(
            window,
            c,
            &[(-4.5, 0.0), (-1.5, 3.0), (4.5, -3.0)],
            false,
            stroke::MARK,
            color,
        );
    })
}

pub fn enter_arrow(color: Rgba) -> Canvas<()> {
    icon(move |c, window| {
        polyline(
            window,
            c,
            &[(-3.5, -7.0), (3.5, 0.0), (-3.5, 7.0)],
            false,
            stroke::BOLD,
            color,
        );
    })
}
