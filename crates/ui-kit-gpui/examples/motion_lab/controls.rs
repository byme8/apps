use gpui::{ClickEvent, Context, Div, div, prelude::*, px};
use ui_kit_gpui::dither::Surface;
use ui_kit_gpui::dither_controls::{Switch, pointer_light, toggle, wake};
use ui_kit_gpui::dither_wave::Spectrum;
use ui_kit_gpui::motion::ease;
use ui_kit_gpui::theme::{Palette, radius, space};

use crate::Lab;
use crate::kit_demo::block;

const SEGMENT: (f32, f32) = (96.0, 28.0);
const SEGMENT_TIME: f64 = 0.35;
const SEGMENTS: [&str; 4] = ["Overview", "Files", "History", "Settings"];
const FILES: [&str; 4] = ["take-05.wav", "take-06.wav", "take-07.wav", "notes.txt"];
const LIST_WIDTH: f32 = 384.0;

pub struct Controls {
    surfaces: [Surface; 4],
    toggles: [Switch; 2],
    segment: usize,
    segment_from: usize,
    segment_at: f64,
}

impl Default for Controls {
    fn default() -> Self {
        Controls {
            surfaces: Default::default(),
            toggles: [Switch::new(false), Switch::new(true)],
            segment: 0,
            segment_from: 0,
            segment_at: f64::NEG_INFINITY,
        }
    }
}

impl Controls {
    pub fn preview() -> Controls {
        Controls {
            toggles: [Switch { on: true, at: 0.2 }, Switch { on: false, at: 0.2 }],
            segment: 3,
            segment_at: 0.2,
            ..Controls::default()
        }
    }
}

pub fn page(lab: &Lab, p: Palette, cx: &mut Context<Lab>) -> Div {
    let now = lab.now();
    let controls = &lab.controls;
    let accent = Spectrum::tone(p.accent);
    let names = ["Start with Windows", "Follow system appearance"];
    let toggles = div()
        .flex()
        .flex_col()
        .gap(px(space::EDGE))
        .children((0..2).map(|i| {
            div()
                .flex()
                .items_center()
                .gap(px(space::EDGE))
                .child(
                    toggle(
                        ("lab-toggle", i),
                        controls.toggles[i],
                        now,
                        &controls.surfaces[i],
                    )
                    .on_click(cx.listener(
                        move |lab, _: &ClickEvent, _, cx| {
                            let now = lab.now();
                            lab.controls.toggles[i].toggle(now);
                            cx.notify();
                        },
                    )),
                )
                .child(names[i])
        }));
    let age = now - controls.segment_at;
    let from = controls.segment_from as f32 * SEGMENT.0;
    let at = from + (controls.segment as f32 * SEGMENT.0 - from) * ease(age, SEGMENT_TIME);
    let segments = div()
        .relative()
        .flex()
        .w(px(SEGMENT.0 * SEGMENTS.len() as f32))
        .h(px(SEGMENT.1))
        .rounded(px(radius::ROW))
        .bg(p.raised)
        .children(wake(
            from,
            at,
            SEGMENT.0,
            age,
            accent,
            &controls.surfaces[2],
        ))
        .child(
            div()
                .absolute()
                .top(px(2.0))
                .left(px(at + 2.0))
                .w(px(SEGMENT.0 - 4.0))
                .h(px(SEGMENT.1 - 4.0))
                .rounded(px(radius::ROW - 2.0))
                .bg(p.raised_hover),
        )
        .children((0..SEGMENTS.len()).map(|i| {
            div()
                .id(("lab-segment", i))
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .w(px(SEGMENT.0))
                .h_full()
                .cursor_pointer()
                .text_color(if controls.segment == i {
                    p.text_strong
                } else {
                    p.text_dim
                })
                .child(SEGMENTS[i])
                .on_click(cx.listener(move |lab, _: &ClickEvent, _, cx| {
                    let now = lab.now();
                    if lab.controls.segment != i {
                        lab.controls.segment_from = lab.controls.segment;
                        lab.controls.segment = i;
                        lab.controls.segment_at = now;
                    }
                    cx.notify();
                }))
        }));
    let list = div()
        .relative()
        .flex()
        .flex_col()
        .w(px(LIST_WIDTH))
        .p(px(space::ITEM_Y))
        .rounded(px(radius::CARD))
        .bg(p.panel)
        .border_1()
        .border_color(p.line)
        .child(pointer_light(
            lab.pointer,
            now,
            accent,
            &controls.surfaces[3],
        ))
        .children(FILES.map(|name| {
            div()
                .relative()
                .flex()
                .items_center()
                .h(px(space::CONTROL_HEIGHT))
                .px(px(space::INSET_PAD))
                .child(name)
        }));
    div()
        .flex()
        .flex_col()
        .gap(px(32.0))
        .p(px(32.0))
        .child(block(
            &p,
            "Toggle",
            "On click a wide dither front sweeps the track, sparse at its leading edge and thickening into the solid on colour.",
            toggles,
        ))
        .child(block(
            &p,
            "Segment change",
            "The highlight glides to the new segment and leaves a dithered wake that fades behind it.",
            segments,
        ))
        .child(block(&p, "Pointer light", "Move the pointer over the list: a faint dithered light follows it and shivers.", list))
}
