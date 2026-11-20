mod draw;
mod nodes;
mod paint;
mod rect;
mod report;

use gpui::{
    AnyElement, App, Context, DispatchPhase, MouseExitEvent, MouseMoveEvent, Window, canvas, div,
    prelude::*,
};

use crate::app::DiskView;
use crate::state::DevView;
use draw::{Align, chip};
use nodes::{collect, find};
use paint::{HoverMap, paint_issues, paint_structure};
use rect::Rect;
use report::{Report, report};
use ui_kit_gpui::inspect;

const DEPTH_COLORS: [u32; 6] = [0x4FC3F7, 0xBA68C8, 0x81C784, 0xFFB74D, 0xF06292, 0xFFF176];
const OVERLAP_COLOR: u32 = 0xFF2BD6;
const CLIP_COLOR: u32 = 0x35D0FF;
const MARK_COLOR: u32 = 0xFFFFFF;
const CHIP_FILL: u32 = 0x090B0F;
const CHIP_FILL_ALPHA: f32 = 235.0 / 255.0;
const CHIP_TEXT: u32 = 0xF3F5F8;

const MIN_OVERLAP: f32 = 1.0;
const TOLERANCE: f32 = 0.5;
const CHIP_FONT: f32 = 11.0;
const CHIP_LINE: f32 = 14.0;
const CHIP_PAD_X: f32 = 5.0;
const CHIP_PAD_Y: f32 = 2.0;

fn paint(mode: DevView, window: &mut Window, cx: &mut App) {
    let bounds = Rect::window(window);
    let nodes = collect(inspect::entries(cx));
    let findings = find(&nodes);

    let state = cx.default_global::<Report>();
    if let Some(path) = &state.path {
        let text = report(bounds, &nodes, &findings);
        if text != state.last {
            if let Err(error) = std::fs::write(path, &text) {
                eprintln!("devtools: cannot write {}: {error}", path.display());
            }
            state.last = text;
        }
    }

    let summary = match mode {
        DevView::Off => return,
        DevView::Structure => {
            let map = std::rc::Rc::new(HoverMap {
                window: bounds,
                boxes: nodes
                    .iter()
                    .map(|node| (node.visible, node.layer, node.depth))
                    .collect(),
            });
            let mouse = window.mouse_position();
            let hover = map
                .at(f32::from(mouse.x), f32::from(mouse.y))
                .filter(|_| window.is_window_hovered());
            paint_structure(window, cx, &nodes, hover);
            let moved = map.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _| {
                let (x, y) = (f32::from(event.position.x), f32::from(event.position.y));
                if phase == DispatchPhase::Bubble && moved.at(x, y) != hover {
                    window.refresh();
                }
            });
            window.on_mouse_event(move |_: &MouseExitEvent, phase, window, _| {
                if phase == DispatchPhase::Bubble && hover.is_some() {
                    window.refresh();
                }
            });
            format!("Inspect: structure, {} boxes.", nodes.len())
        }
        DevView::Issues => {
            paint_issues(window, cx, &nodes, &findings);
            format!(
                "Inspect: issues, {} overlapping, {} clipped.",
                findings.overlaps.len(),
                findings.clipped.len(),
            )
        }
    };
    chip(
        window,
        cx,
        ((bounds.l + bounds.r) / 2.0, bounds.b - 8.0),
        (Align::Center, Align::End),
        format!("{summary} F12 switches view."),
        bounds,
    );
}

pub fn overlay(
    view: &mut DiskView,
    _window: &mut Window,
    cx: &mut Context<DiskView>,
) -> AnyElement {
    let mode = view.state.dev_view;
    if mode == DevView::Off && cx.default_global::<Report>().path.is_none() {
        return div().into_any_element();
    }
    div()
        .absolute()
        .inset_0()
        .child(
            canvas(
                |_, _, _| {},
                move |_, _, window, cx| paint(mode, window, cx),
            )
            .size_full(),
        )
        .into_any_element()
}
