use std::collections::HashMap;

use gpui::{Context, Pixels, Point, ScrollHandle, Subscription, UniformListScrollHandle};

use crate::app::DiskView;
use crate::autoscroll::AutoScroll;
use crate::tree::NodeId;
use ui_kit_gpui::motion::Tween;

mod menu;
mod rows;
mod strip;

use menu::{Menu, dismiss_menu};
pub use strip::render;

struct ColumnView {
    scroll: UniformListScrollHandle,
    highlight: Option<Tween>,
}

#[derive(Default)]
pub struct ColumnsUi {
    strip: ScrollHandle,
    views: HashMap<(usize, NodeId), ColumnView>,
    menu: Option<Menu>,
    keys_closing_menu: Option<Subscription>,
    pub auto: Option<AutoScroll>,
    keys_ending_autoscroll: Option<Subscription>,
    spans: Vec<(f32, f32, (usize, NodeId))>,
}

fn start_autoscroll(view: &mut DiskView, at: Point<Pixels>, cx: &mut Context<DiskView>) {
    dismiss_menu(view);
    let ui = &mut view.columns;
    let x = f32::from(at.x - ui.strip.bounds().origin.x - ui.strip.offset().x);
    let column = ui
        .spans
        .iter()
        .find(|(l, r, _)| (*l..*r).contains(&x))
        .map(|s| s.2);
    ui.auto = Some(AutoScroll::new(at, column));
    if ui.keys_ending_autoscroll.is_none() {
        ui.keys_ending_autoscroll = Some(cx.observe_keystrokes(|view, _, _, cx| {
            if view.columns.auto.take().is_some() {
                cx.notify();
            }
        }));
    }
    cx.notify();
}

#[derive(Clone, Copy)]
struct Col {
    index: usize,
    parent: NodeId,
    parent_size: u64,
    selected: Option<NodeId>,
    focused: bool,
    live: bool,
    grow: f32,
    highlight: Option<f32>,
}
