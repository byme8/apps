use gpui::{AnyElement, ClickEvent, Context, Div, Rgba, div, prelude::*, px};
use ui_kit_gpui::dither::Surface;
use ui_kit_gpui::dither_meter::{BUSY_SIZE, busy, busy_bar, progress, working_layer};
use ui_kit_gpui::dither_wave::{Ripple, Shape, Spectrum, Wave};
use ui_kit_gpui::spinner::spinner;
use ui_kit_gpui::theme::{self, Palette, space, text};
use ui_kit_gpui::widgets::{button, meter, primary_button};

use crate::Lab;

const BAR_WIDTH: f32 = 260.0;
const PROGRESS_PERIOD: f64 = 6.0;

const WORK_TIME: f64 = 3.5;

#[derive(Default)]
pub struct Demo {
    waves: [Wave; 3],
    started: [Option<f64>; 3],
    surfaces: [Surface; 19],
    ripples: [Ripple; 3],
}

impl Demo {
    pub fn play(&mut self, index: usize, at: f64, now: f64) {
        match self.started[index] {
            Some(started) if now < started + WORK_TIME => {}
            Some(_) => self.started[index] = None,
            None => {
                self.started[index] = Some(at);
                self.waves[index].play(at + WORK_TIME, now, &Shape::CONTROL);
            }
        }
    }

    fn stage(&self, index: usize, now: f64) -> usize {
        match self.started[index] {
            Some(started) if now >= started + WORK_TIME => 2,
            Some(started) if now >= started => 1,
            _ => 0,
        }
    }
}

pub fn block(
    p: &Palette,
    title: &'static str,
    note: &'static str,
    content: impl IntoElement,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(space::ITEM_Y))
        .child(
            div()
                .font_weight(theme::STRONG)
                .text_color(p.text_strong)
                .child(title),
        )
        .child(
            div()
                .text_size(px(text::SMALL))
                .text_color(p.text_dim)
                .child(note),
        )
        .child(div().pt(px(space::ITEM_Y)).child(content))
}

fn labelled_row(p: &Palette, name: &'static str, content: impl IntoElement) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(space::EDGE))
        .child(div().w(px(150.0)).text_color(p.text_dim).child(name))
        .child(content)
}

pub fn page(lab: &Lab, p: Palette, cx: &mut Context<Lab>) -> Div {
    let now = lab.now();
    let demo = &lab.kit;
    let spectra = [
        Spectrum::ink(p.on_fill),
        Spectrum::ink(p.on_fill),
        Spectrum::tone(p.accent),
    ];
    let labels = [
        ["Push 3 commits", "Pushing", "Pushed"],
        ["Delete 14 items", "Deleting", "Deleted"],
        ["Scan drive", "Scanning", "Scan again"],
    ];
    let buttons = (0..3).map(|i| {
        let stage = demo.stage(i, now);
        let label = labels[i][stage];
        let base = match i {
            0 => primary_button(("wave-button", i), label, p.primary, true),
            1 => primary_button(("wave-button", i), label, p.danger, true),
            _ => button(("wave-button", i), label, true),
        };
        base.relative()
            .w(px(150.0))
            .when(stage == 1, |b| {
                b.child(working_layer(
                    now,
                    Shape::CONTROL,
                    spectra[i],
                    &demo.surfaces[9 + i],
                ))
            })
            .children(demo.waves[i].layer(now, Shape::CONTROL, spectra[i], &demo.surfaces[i]))
            .on_click(cx.listener(move |lab, _: &ClickEvent, _, cx| {
                let now = lab.now();
                lab.kit.play(i, now, now);
                cx.notify();
            }))
            .into_any_element()
    });
    let plain = ["Open", "Remove", "Cancel"];
    let clicks = (0..3).map(|i| {
        let base = match i {
            0 => primary_button(("ripple-button", i), plain[i], p.primary, true),
            1 => primary_button(("ripple-button", i), plain[i], p.danger, true),
            _ => button(("ripple-button", i), plain[i], true),
        };
        base.relative()
            .w(px(150.0))
            .children(demo.ripples[i].layer(
                now,
                theme::radius::BUTTON,
                spectra[i],
                &demo.surfaces[16 + i],
            ))
            .on_click(cx.listener(move |lab, e: &ClickEvent, _, cx| {
                let now = lab.now();
                lab.kit.ripples[i].play(e.position(), now);
                cx.notify();
            }))
            .into_any_element()
    });
    let frac = ((now / PROGRESS_PERIOD).fract() * 1.25).min(1.0) as f32;
    let bar = |content: AnyElement| div().w(px(BAR_WIDTH)).child(content);
    let tones: [(&'static str, Rgba); 2] = [
        ("Progress, success", p.success),
        ("Progress, accent", p.accent),
    ];
    let mut bars = div().flex().flex_col().gap(px(space::EDGE));
    for (i, (name, color)) in tones.into_iter().enumerate() {
        bars = bars.child(labelled_row(
            &p,
            name,
            bar(
                progress(frac, now, Spectrum::tone(color), &demo.surfaces[3 + i])
                    .into_any_element(),
            ),
        ));
    }
    bars = bars
        .child(labelled_row(
            &p,
            "Progress, rainbow",
            bar(progress(frac, now, Spectrum::rainbow(0.76), &demo.surfaces[5]).into_any_element()),
        ))
        .child(labelled_row(
            &p,
            "Kit meter today",
            bar(meter(frac, p.success).into_any_element()),
        ));
    let busy_row = div()
        .flex()
        .flex_col()
        .gap(px(space::EDGE))
        .child(labelled_row(
            &p,
            "Pulse: 16, 24, 32, 48",
            div()
                .flex()
                .items_center()
                .gap(px(space::EDGE))
                .child(busy(now, 16.0, Spectrum::tone(p.accent), &demo.surfaces[6]))
                .child(busy(
                    now,
                    BUSY_SIZE,
                    Spectrum::tone(p.accent),
                    &demo.surfaces[7],
                ))
                .child(busy(
                    now,
                    32.0,
                    Spectrum::tone(p.accent),
                    &demo.surfaces[12],
                ))
                .child(busy(
                    now,
                    48.0,
                    Spectrum::tone(p.accent),
                    &demo.surfaces[13],
                )),
        ))
        .child(labelled_row(
            &p,
            "Pulse: text ink, rainbow",
            div()
                .flex()
                .items_center()
                .gap(px(space::EDGE))
                .child(busy(
                    now,
                    BUSY_SIZE,
                    Spectrum::ink(p.text_strong),
                    &demo.surfaces[14],
                ))
                .child(busy(now, 32.0, Spectrum::rainbow(0.5), &demo.surfaces[15])),
        ))
        .child(labelled_row(
            &p,
            "Busy bar",
            bar(busy_bar(now, Spectrum::tone(p.accent), &demo.surfaces[8]).into_any_element()),
        ))
        .child(labelled_row(
            &p,
            "Kit spinner today",
            spinner(now, 14.0, p.text_dim),
        ));
    div()
        .flex()
        .flex_col()
        .gap(px(32.0))
        .p(px(32.0))
        .child(block(
            &p,
            "Button at work",
            "Click: the rim runs and shivers while the work takes its time (3.5 s here), then a wave marks the result.",
            div().flex().gap(px(space::EDGE)).children(buttons),
        ))
        .child(block(
            &p,
            "Button click",
            "An instant action: a small ripple leaves the point you clicked. No working state.",
            div().flex().gap(px(space::EDGE)).children(clicks),
        ))
        .child(block(
            &p,
            "Progress",
            "dither_meter::progress: the value is the wave front; the fill behind it stays lit. Loops here to show it.",
            bars,
        ))
        .child(block(
            &p,
            "Busy",
            "dither_meter::busy and busy_bar: a pulse that leaves the middle and fades, and a bar that flows, for work of unknown length.",
            busy_row,
        ))
}
