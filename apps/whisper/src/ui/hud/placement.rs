use gpui::{App, Bounds, Pixels, Point, Size, point, px};

const POINTER_GAP: f32 = 18.0;
const SCREEN_INSET: f32 = 8.0;

#[cfg(target_os = "macos")]
fn pointer(cx: &App) -> Option<Point<Pixels>> {
    let at = objc2_app_kit::NSEvent::mouseLocation();
    let primary = cx.primary_display()?.bounds();
    Some(point(
        px(at.x as f32),
        primary.origin.y + primary.size.height - px(at.y as f32),
    ))
}

#[cfg(not(target_os = "macos"))]
fn pointer(_: &App) -> Option<Point<Pixels>> {
    None
}

fn work_area(at: Option<Point<Pixels>>, cx: &App) -> Option<Bounds<Pixels>> {
    let displays = cx.displays();
    at.and_then(|at| displays.iter().find(|d| d.bounds().contains(&at)).cloned())
        .or_else(|| cx.primary_display())
        .map(|display| display.visible_bounds())
}

fn inside(origin: Point<Pixels>, content: Size<Pixels>, area: Bounds<Pixels>) -> Point<Pixels> {
    let inset = px(SCREEN_INSET);
    let x = origin.x.clamp(
        area.left() + inset,
        (area.right() - content.width - inset).max(area.left() + inset),
    );
    let y = origin.y.clamp(
        area.top() + inset,
        (area.bottom() - content.height - inset).max(area.top() + inset),
    );
    point(x, y)
}

pub fn place(anchor: Option<Point<Pixels>>, content: Size<Pixels>, cx: &App) -> Point<Pixels> {
    let at = anchor.or_else(|| pointer(cx));
    let Some(area) = work_area(at, cx) else {
        return point(px(0.0), px(0.0));
    };
    if let Some(anchor) = anchor {
        return inside(anchor, content, area);
    }
    let at = at.unwrap_or_else(|| area.center());
    let below = at.y + px(POINTER_GAP);
    let y = if below + content.height > area.bottom() {
        at.y - px(POINTER_GAP) - content.height
    } else {
        below
    };
    inside(point(at.x, y), content, area)
}
