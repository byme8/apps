use gpui::{
    AnyElement, ClickEvent, Context, Div, MouseMoveEvent, Pixels, Point, Window, div, prelude::*,
    px,
};
use ui_kit_gpui::dither::Surface;
use ui_kit_gpui::dither_controls::{Switch, pointer_light, toggle, wake};
use ui_kit_gpui::dither_meter::{BUSY_SIZE, busy, busy_bar, progress, working_layer};
use ui_kit_gpui::dither_reveal::{Bar, RESOLVE_TIME, cover, skeleton};
use ui_kit_gpui::dither_wave::{Ripple, Shape, Spectrum, Wave};
use ui_kit_gpui::motion::ease;
use ui_kit_gpui::spinner::spinner;
use ui_kit_gpui::theme::{palette, radius, space, text};
use ui_kit_gpui::widgets::{button, meter, primary_button};

use crate::Showcase;
use crate::page::{block, caption, page};

const WORK_TIME: f64 = 3.5;
const PROGRESS_PERIOD: f64 = 6.0;
const BUTTON_WIDTH: f32 = 150.0;
const BAR_WIDTH: f32 = 240.0;
const COLUMN: f32 = 440.0;
const CARD: (f32, f32) = (300.0, 86.0);
const BARS: [Bar; 5] = [
    Bar {
        left: 0.0,
        top: 0.0,
        width: 40.0,
        height: 40.0,
    },
    Bar {
        left: 52.0,
        top: 5.0,
        width: 180.0,
        height: 10.0,
    },
    Bar {
        left: 52.0,
        top: 25.0,
        width: 120.0,
        height: 10.0,
    },
    Bar {
        left: 0.0,
        top: 56.0,
        width: 300.0,
        height: 10.0,
    },
    Bar {
        left: 0.0,
        top: 76.0,
        width: 240.0,
        height: 10.0,
    },
];
const SEGMENT: (f32, f32) = (66.0, 28.0);
const SEGMENT_TIME: f64 = 0.35;
const SEGMENTS: [&str; 4] = ["Overview", "Files", "History", "Settings"];
const FILES: [&str; 3] = ["take-05.wav", "take-06.wav", "take-07.wav"];

#[derive(Default)]
pub struct Demo {
    surfaces: [Surface; 17],
    started: [Option<f64>; 2],
    waves: [Wave; 2],
    ripples: [Ripple; 2],
    loaded: Switch,
    toggles: [Switch; 2],
    segment: usize,
    segment_from: usize,
    segment_at: f64,
    pointer: Option<Point<Pixels>>,
}

impl Demo {
    pub fn new() -> Demo {
        Demo {
            toggles: [Switch::new(false), Switch::new(true)],
            ..Demo::default()
        }
    }

    fn work(&mut self, index: usize, now: f64) {
        match self.started[index] {
            Some(started) if now < started + WORK_TIME => {}
            Some(_) => self.started[index] = None,
            None => {
                self.started[index] = Some(now);
                self.waves[index].play(now + WORK_TIME, now, &Shape::CONTROL);
            }
        }
    }

    fn stage(&self, index: usize, now: f64) -> usize {
        match self.started[index] {
            Some(started) if now >= started + WORK_TIME => 2,
            Some(_) => 1,
            None => 0,
        }
    }
}

fn row(name: &'static str, content: impl IntoElement) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(space::EDGE))
        .child(div().w(px(120.0)).child(caption(name)))
        .child(content)
}

fn buttons(d: &Demo, now: f64, cx: &mut Context<Showcase>) -> Div {
    let p = palette();
    let spectra = [Spectrum::ink(p.on_fill), Spectrum::tone(p.accent)];
    let labels = [
        ["Push 3 commits", "Pushing", "Pushed"],
        ["Scan drive", "Scanning", "Scan again"],
    ];
    let working = (0..2).map(|i| {
        let stage = d.stage(i, now);
        let base = match i {
            0 => primary_button(("dither-work", i), labels[i][stage], p.primary, true),
            _ => button(("dither-work", i), labels[i][stage], true),
        };
        base.relative()
            .w(px(BUTTON_WIDTH))
            .when(stage == 1, |b| {
                b.child(working_layer(
                    now,
                    Shape::CONTROL,
                    spectra[i],
                    &d.surfaces[i],
                ))
            })
            .children(d.waves[i].layer(now, Shape::CONTROL, spectra[i], &d.surfaces[2 + i]))
            .on_click(cx.listener(move |view, _: &ClickEvent, _, cx| {
                let now = view.now();
                view.dither.work(i, now);
                cx.notify();
            }))
            .into_any_element()
    });
    let instant = ["Open", "Cancel"];
    let clicks = (0..2).map(|i| {
        let base = match i {
            0 => primary_button(("dither-click", i), instant[i], p.primary, true),
            _ => button(("dither-click", i), instant[i], true),
        };
        base.relative()
            .w(px(BUTTON_WIDTH))
            .children(d.ripples[i].layer(now, radius::BUTTON, spectra[i], &d.surfaces[4 + i]))
            .on_click(cx.listener(move |view, e: &ClickEvent, _, cx| {
                let now = view.now();
                view.dither.ripples[i].play(e.position(), now);
                cx.notify();
            }))
            .into_any_element()
    });
    div()
        .flex()
        .flex_col()
        .gap(px(space::EDGE))
        .child(row(
            "Working, then wave",
            div().flex().gap(px(space::EDGE)).children(working),
        ))
        .child(row(
            "Click ripple",
            div().flex().gap(px(space::EDGE)).children(clicks),
        ))
}

fn meters(d: &Demo, now: f64) -> Div {
    let p = palette();
    let frac = ((now / PROGRESS_PERIOD).fract() * 1.25).min(1.0) as f32;
    let accent = Spectrum::tone(p.accent);
    let bar = |content: AnyElement| div().w(px(BAR_WIDTH)).child(content);
    div()
        .flex()
        .flex_col()
        .gap(px(space::EDGE))
        .child(row(
            "dither_meter::progress",
            bar(progress(frac, now, Spectrum::tone(p.success), &d.surfaces[6]).into_any_element()),
        ))
        .child(row(
            "widgets::meter",
            bar(meter(frac, p.success).into_any_element()),
        ))
        .child(row(
            "dither_meter::busy_bar",
            bar(busy_bar(now, accent, &d.surfaces[7]).into_any_element()),
        ))
        .child(row(
            "dither_meter::busy",
            div()
                .flex()
                .items_center()
                .gap(px(space::EDGE))
                .child(busy(now, BUSY_SIZE, accent, &d.surfaces[8]))
                .child(busy(now, 32.0, accent, &d.surfaces[9]))
                .child(busy(
                    now,
                    48.0,
                    Spectrum::ink(p.text_strong),
                    &d.surfaces[10],
                )),
        ))
        .child(row("spinner::spinner", spinner(now, 14.0, p.text_dim)))
}

fn reveal(d: &Demo, now: f64, cx: &mut Context<Showcase>) -> Div {
    let p = palette();
    let hidden = 1.0 - d.loaded.shown(now, RESOLVE_TIME);
    let line = |top: f32, left: f32, words: &'static str, strong: bool| {
        div()
            .absolute()
            .top(px(top))
            .left(px(left))
            .text_color(if strong { p.text_strong } else { p.text_dim })
            .child(words)
    };
    let content = div()
        .relative()
        .w(px(CARD.0))
        .h(px(CARD.1))
        .text_size(px(text::SMALL))
        .child(
            div()
                .absolute()
                .size(px(40.0))
                .rounded(px(radius::ROW))
                .bg(p.accent),
        )
        .child(line(1.0, 52.0, "node_modules", true))
        .child(line(21.0, 52.0, "2.3 GB in 41 208 files", false))
        .child(line(
            52.0,
            0.0,
            "Last changed 14 days ago, never opened since.",
            false,
        ))
        .child(line(
            72.0,
            0.0,
            "Safe to delete: restored by npm install.",
            false,
        ))
        .children(cover(
            hidden,
            p.panel,
            Spectrum::tone(p.accent),
            &d.surfaces[11],
        ))
        .children(skeleton(
            hidden,
            now,
            &BARS,
            Spectrum::ink(p.text_dim),
            &d.surfaces[12],
        ));
    let load = button(
        "dither-load",
        if d.loaded.on { "Unload" } else { "Load" },
        true,
    )
    .on_click(cx.listener(|view, _: &ClickEvent, _, cx| {
        let now = view.now();
        view.dither.loaded.toggle(now);
        cx.notify();
    }));
    let surface = div()
        .p(px(space::INSET_PAD))
        .rounded(px(radius::CARD))
        .bg(p.panel)
        .child(content);
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(space::EDGE))
        .child(surface)
        .child(load)
}

fn controls(d: &Demo, now: f64, cx: &mut Context<Showcase>) -> Div {
    let p = palette();
    let accent = Spectrum::tone(p.accent);
    let toggles = div()
        .flex()
        .items_center()
        .gap(px(space::EDGE))
        .children((0..2).map(|i| {
            toggle(("dither-toggle", i), d.toggles[i], now, &d.surfaces[13 + i]).on_click(
                cx.listener(move |view, _: &ClickEvent, _, cx| {
                    let now = view.now();
                    view.dither.toggles[i].toggle(now);
                    cx.notify();
                }),
            )
        }));
    let age = now - d.segment_at;
    let from = d.segment_from as f32 * SEGMENT.0;
    let at = from + (d.segment as f32 * SEGMENT.0 - from) * ease(age, SEGMENT_TIME);
    let segments = div()
        .relative()
        .flex()
        .w(px(SEGMENT.0 * SEGMENTS.len() as f32))
        .h(px(SEGMENT.1))
        .rounded(px(radius::ROW))
        .bg(p.raised)
        .children(wake(from, at, SEGMENT.0, age, accent, &d.surfaces[15]))
        .child(
            div()
                .absolute()
                .top(px(2.0))
                .left(px(at + 2.0))
                .w(px(SEGMENT.0 - 4.0))
                .h(px(SEGMENT.1 - 4.0))
                .rounded(px(radius::ROW - 2.0))
                .bg(p.select),
        )
        .children((0..SEGMENTS.len()).map(|i| {
            div()
                .id(("dither-segment", i))
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .w(px(SEGMENT.0))
                .h_full()
                .cursor_pointer()
                .text_color(if d.segment == i {
                    p.text_strong
                } else {
                    p.text_dim
                })
                .child(SEGMENTS[i])
                .on_click(cx.listener(move |view, _: &ClickEvent, _, cx| {
                    let now = view.now();
                    let d = &mut view.dither;
                    if d.segment != i {
                        (d.segment_from, d.segment, d.segment_at) = (d.segment, i, now);
                    }
                    cx.notify();
                }))
        }));
    div()
        .flex()
        .flex_col()
        .gap(px(space::EDGE))
        .child(row("dither_controls::toggle", toggles))
        .child(row("dither_controls::wake", segments))
}

fn light(d: &Demo, now: f64, cx: &mut Context<Showcase>) -> Div {
    let p = palette();
    div()
        .relative()
        .flex()
        .flex_col()
        .w(px(CARD.0))
        .on_mouse_move(cx.listener(|view, e: &MouseMoveEvent, _, cx| {
            view.dither.pointer = Some(e.position);
            cx.notify();
        }))
        .child(pointer_light(
            d.pointer,
            now,
            Spectrum::tone(p.accent),
            &d.surfaces[16],
        ))
        .children(FILES.map(|name| {
            div()
                .relative()
                .flex()
                .items_center()
                .h(px(space::CONTROL_HEIGHT))
                .px(px(space::INSET_PAD))
                .child(name)
        }))
}

pub fn page_view(
    view: &mut Showcase,
    window: &mut Window,
    cx: &mut Context<Showcase>,
) -> AnyElement {
    window.request_animation_frame();
    let now = view.now();
    let d = &view.dither;
    let pair = |left: Div, right: Div| {
        div()
            .flex()
            .gap(px(crate::page::BLOCK_GAP))
            .child(left.w(px(COLUMN)))
            .child(right.flex_1())
    };
    page(
        "Dither motion",
        "Ordered-dither effects drawn by the kit, shown beside the meter and spinner they sit next to. Click the buttons, toggles and segments.",
    )
    .child(block("Buttons", Some("dither_meter::working_layer, dither_wave::Wave and Ripple"), buttons(d, now, cx)))
    .child(pair(
        block("Progress and busy", Some("dither_meter"), meters(d, now)),
        block("Skeleton and resolve", Some("dither_reveal::skeleton, cover"), reveal(d, now, cx)),
    ))
    .child(pair(
        block("Toggle and segment wake", Some("dither_controls"), controls(d, now, cx)),
        block("Pointer light", Some("dither_controls::pointer_light"), light(d, now, cx)),
    ))
    .into_any_element()
}
