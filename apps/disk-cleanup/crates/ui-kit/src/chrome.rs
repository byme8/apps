use egui::{
    Context, CursorIcon, Id, LayerId, Order, PointerButton, Rect, ResizeDirection, Sense, Stroke,
    StrokeKind, Ui, UiBuilder, ViewportCommand, pos2, vec2,
};

use crate::theme::{Theme, tint};
use crate::widgets::outline;

pub const TITLE_HEIGHT: f32 = 42.0;
const BUTTON_WIDTH: f32 = 46.0;
const GRIP: f32 = 5.0;

pub fn title_bar<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    let bar = ui.max_rect();
    let maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));
    let drag = ui.interact(bar, ui.scope_id().with("drag"), Sense::click_and_drag());
    if drag.double_clicked() {
        ui.ctx()
            .send_viewport_cmd(ViewportCommand::Maximized(!maximized));
    } else if drag.drag_started_by(PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }

    let controls = Rect::from_min_max(
        pos2(bar.right() - 3.0 * BUTTON_WIDTH, bar.top()),
        bar.right_bottom(),
    );
    window_controls(ui, controls, maximized);

    let row = ui.spacing().interact_size.y;
    let content = Rect::from_min_max(
        pos2(bar.left() + 14.0, bar.center().y - row / 2.0),
        pos2(controls.left() - 10.0, bar.center().y + row / 2.0),
    );
    ui.scope_builder(UiBuilder::new().max_rect(content), add_contents)
        .inner
}

fn window_controls(ui: &mut Ui, rect: Rect, maximized: bool) {
    use ViewportCommand as Cmd;
    let theme = Theme::of(ui.ctx());
    let palette = &theme.palette;
    let buttons = [
        ("Minimize", Cmd::Minimized(true)),
        (
            if maximized { "Restore" } else { "Maximize" },
            Cmd::Maximized(!maximized),
        ),
        ("Close", Cmd::Close),
    ];
    for (i, (name, command)) in buttons.into_iter().enumerate() {
        let slot = Rect::from_min_size(
            pos2(rect.left() + i as f32 * BUTTON_WIDTH, rect.top()),
            vec2(BUTTON_WIDTH, rect.height()),
        );
        let resp = ui.interact(slot, ui.scope_id().with(("window", i)), Sense::click());
        let closing = matches!(command, Cmd::Close);
        let painter = ui.painter_at(slot);
        let ink = if !resp.hovered() {
            palette.text_dim
        } else if closing {
            painter.rect_filled(slot, 0.0, palette.danger);
            palette.canvas
        } else {
            painter.rect_filled(slot, 0.0, palette.raised_hover);
            palette.text_strong
        };
        let stroke = Stroke::new(1.2, ink);
        let c = slot.center();
        match command {
            Cmd::Minimized(_) => {
                painter.hline(c.x - 5.0..=c.x + 5.0, c.y, stroke);
            }
            Cmd::Maximized(_) if maximized => {
                let front = Rect::from_center_size(c + vec2(-1.0, 1.0), vec2(8.0, 8.0));
                let back = front.translate(vec2(2.5, -2.5));
                painter.rect_stroke(back, 1.0, stroke, StrokeKind::Middle);
                painter.rect_filled(front, 1.0, palette.panel);
                painter.rect_stroke(front, 1.0, stroke, StrokeKind::Middle);
            }
            Cmd::Maximized(_) => {
                let square = Rect::from_center_size(c, vec2(10.0, 10.0));
                painter.rect_stroke(square, 1.0, stroke, StrokeKind::Middle);
            }
            _ => {
                painter.line_segment([c + vec2(-5.0, -5.0), c + vec2(5.0, 5.0)], stroke);
                painter.line_segment([c + vec2(-5.0, 5.0), c + vec2(5.0, -5.0)], stroke);
            }
        }
        if resp.on_hover_text(name).clicked() {
            ui.ctx().send_viewport_cmd(command);
        }
    }
}

pub fn window_edges(ctx: &Context) {
    if ctx.input(|i| i.viewport().maximized.unwrap_or(false)) {
        return;
    }
    let rect = ctx.content_rect();
    let layer = LayerId::new(Order::Foreground, Id::unique("window_edge"));
    let edge = tint(Theme::of(ctx).palette.line_strong, 0.6);
    outline(&ctx.layer_painter(layer), rect, 0.0, edge);

    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
        return;
    };
    let north = pos.y <= rect.top() + GRIP;
    let south = pos.y >= rect.bottom() - GRIP;
    let west = pos.x <= rect.left() + GRIP;
    let east = pos.x >= rect.right() - GRIP;
    let (direction, cursor) = match (north, south, west, east) {
        (true, _, true, _) => (ResizeDirection::NorthWest, CursorIcon::ResizeNorthWest),
        (true, _, _, true) => (ResizeDirection::NorthEast, CursorIcon::ResizeNorthEast),
        (_, true, true, _) => (ResizeDirection::SouthWest, CursorIcon::ResizeSouthWest),
        (_, true, _, true) => (ResizeDirection::SouthEast, CursorIcon::ResizeSouthEast),
        (true, ..) => (ResizeDirection::North, CursorIcon::ResizeNorth),
        (_, true, ..) => (ResizeDirection::South, CursorIcon::ResizeSouth),
        (_, _, true, _) => (ResizeDirection::West, CursorIcon::ResizeWest),
        (_, _, _, true) => (ResizeDirection::East, CursorIcon::ResizeEast),
        _ => return,
    };
    ctx.set_cursor_icon(cursor);
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
    }
}
