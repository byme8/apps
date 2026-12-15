use gpui::{Div, Rgba, Stateful, div, prelude::*, px};
use ui_kit_gpui::dither::Surface;
use ui_kit_gpui::dither_wave::{Shape, Spectrum, Wave};
use ui_kit_gpui::motion::ease;
use ui_kit_gpui::theme::{self, Palette, hex, radius, space, text, tint};

pub const STAGGER: f64 = 0.35;
const WIDTH: f32 = 300.0;
const HEIGHT: f32 = 330.0;
const HUES: [f32; 3] = [0.76, 0.06, 0.48];

#[derive(Clone, Copy, Default)]
pub struct Flip {
    pub wave: Wave,
    pub to: bool,
}

impl Flip {
    pub fn play(&mut self, at: f64, now: f64) {
        if self.wave.play(at, now, &Shape::CARD) {
            self.to = !self.to;
        }
    }
}

struct Face {
    title: &'static str,
    figure: &'static str,
    unit: &'static str,
    rows: [(&'static str, &'static str); 2],
    action: &'static str,
    primary: bool,
}

const FACES: [[Face; 2]; 3] = [
    [
        Face {
            title: "Delete marked items",
            figure: "2.3",
            unit: "GB in 14 items",
            rows: [("Largest", "node_modules"), ("Drive", "C: · 41 GB free")],
            action: "Delete 14 items",
            primary: true,
        },
        Face {
            title: "Deleted",
            figure: "2.3",
            unit: "GB freed",
            rows: [("Drive", "C: · 43.3 GB free"), ("Took", "4 s")],
            action: "Scan again",
            primary: false,
        },
    ],
    [
        Face {
            title: "Push to origin",
            figure: "3",
            unit: "commits ahead",
            rows: [("Branch", "motion-lab"), ("Checks", "24 of 24 passed")],
            action: "Push 3 commits",
            primary: true,
        },
        Face {
            title: "Pushed",
            figure: "0",
            unit: "commits ahead",
            rows: [("Branch", "motion-lab"), ("Remote", "up to date")],
            action: "Open pull request",
            primary: false,
        },
    ],
    [
        Face {
            title: "Recording",
            figure: "02:14",
            unit: "elapsed",
            rows: [("Input", "Studio microphone"), ("Level", "-12 dB")],
            action: "Stop recording",
            primary: true,
        },
        Face {
            title: "Take saved",
            figure: "02:14",
            unit: "take 7",
            rows: [("File", "take-07.wav"), ("Size", "23 MB")],
            action: "Record again",
            primary: false,
        },
    ],
];

struct Ink {
    strong: Rgba,
    dim: Rgba,
    inset: Rgba,
    button: Rgba,
    on_button: Rgba,
}

fn layout(face: &Face, ink: &Ink) -> Div {
    let row = |(name, value): (&'static str, &'static str)| {
        div()
            .flex()
            .justify_between()
            .child(div().text_color(ink.dim).child(name))
            .child(div().text_color(ink.strong).child(value))
    };
    div()
        .absolute()
        .inset_0()
        .flex()
        .flex_col()
        .gap(px(space::EDGE))
        .p(px(space::DIALOG_PAD))
        .child(
            div()
                .text_color(ink.strong)
                .font_weight(theme::STRONG)
                .child(face.title),
        )
        .child(
            div()
                .flex()
                .items_baseline()
                .justify_center()
                .gap(px(space::ITEM_X))
                .py(px(space::EDGE))
                .child(
                    div()
                        .text_size(px(40.0))
                        .text_color(ink.strong)
                        .child(face.figure),
                )
                .child(div().text_color(ink.dim).child(face.unit)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(space::ITEM_Y))
                .p(px(space::INSET_PAD))
                .rounded(px(radius::CARD))
                .bg(ink.inset)
                .children(face.rows.map(row)),
        )
        .child(div().flex_1())
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .h(px(space::WIDE_BUTTON_HEIGHT + 4.0))
                .rounded_full()
                .bg(ink.button)
                .text_color(ink.on_button)
                .font_weight(theme::MEDIUM)
                .child(face.action),
        )
}

fn face(face: &Face, p: &Palette, shown: f32, rise: f32, split: f32) -> Div {
    let clear = Rgba { a: 0.0, ..p.canvas };
    let ghost = |color: Rgba, dx: f32| {
        let tone = tint(color, 0.75);
        layout(
            face,
            &Ink {
                strong: tone,
                dim: tint(color, 0.45),
                inset: clear,
                button: clear,
                on_button: tone,
            },
        )
        .left(px(dx))
    };
    let (button, on_button) = if face.primary {
        (p.text_strong, p.canvas)
    } else {
        (p.raised_hover, p.text_strong)
    };
    let ink = Ink {
        strong: p.text_strong,
        dim: p.text_dim,
        inset: p.raised,
        button,
        on_button,
    };
    div()
        .absolute()
        .inset_0()
        .top(px(rise))
        .opacity(shown)
        .when(split > 0.3, |d| {
            d.child(ghost(hex(0xff3355), -split))
                .child(ghost(hex(0x22ccff), split))
        })
        .child(layout(face, &ink))
}

pub fn card(index: usize, flip: Flip, now: f64, surface: Surface, p: Palette) -> Stateful<Div> {
    let t = flip.wave.age(now);
    let [from, to] = if flip.to {
        [&FACES[index][0], &FACES[index][1]]
    } else {
        [&FACES[index][1], &FACES[index][0]]
    };
    let base = div()
        .id(("flip-card", index))
        .relative()
        .w(px(WIDTH))
        .h(px(HEIGHT))
        .rounded(px(Shape::CARD.corner))
        .bg(p.panel)
        .border_1()
        .border_color(p.line)
        .cursor_pointer()
        .overflow_hidden()
        .text_size(px(text::BODY));
    let content = if (0.0..Shape::CARD.duration).contains(&t) {
        let arrived = ease(t - 0.95, 0.5);
        base.child(face(
            from,
            &p,
            1.0 - ease(t - 0.3, 0.65),
            -14.0 * ease(t - 0.1, 0.9),
            5.0 * ease(t, 0.6),
        ))
        .child(face(
            to,
            &p,
            arrived,
            10.0 * (1.0 - arrived),
            4.0 * (1.0 - ease(t - 0.95, 0.9)),
        ))
    } else {
        base.child(face(if t < 0.0 { from } else { to }, &p, 1.0, 0.0, 0.0))
    };
    content.children(
        flip.wave
            .layer(now, Shape::CARD, Spectrum::rainbow(HUES[index]), &surface),
    )
}
