use gpui::{ClickEvent, Context, Div, div, point, prelude::*, px};
use ui_kit_gpui::dither::Surface;
use ui_kit_gpui::dither_controls::Switch;
use ui_kit_gpui::dither_reveal::{Bar, RESOLVE_TIME, cover, skeleton};
use ui_kit_gpui::dither_wave::{Ripple, Spectrum};
use ui_kit_gpui::theme::{self, Palette, radius, space, text};
use ui_kit_gpui::widgets::button;

use crate::Lab;
use crate::kit_demo::block;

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
const ROWS: [&str; 4] = ["Documents", "Downloads", "node_modules", "Recordings"];

#[derive(Default)]
pub struct More {
    surfaces: [Surface; 7],
    loaded: Switch,
    toast: Switch,
    selected: usize,
    ripples: [Ripple; 4],
}

impl More {
    pub fn preview() -> More {
        let mut more = More {
            loaded: Switch { on: true, at: 0.2 },
            toast: Switch { on: true, at: 0.0 },
            selected: 1,
            ..More::default()
        };
        more.ripples[1].play(point(px(190.0), px(512.0)), 0.25);
        more
    }
}

fn loaded_content(p: &Palette) -> Div {
    let line = |top: f32, words: &'static str, strong: bool| {
        div()
            .absolute()
            .top(px(top))
            .text_color(if strong { p.text_strong } else { p.text_dim })
            .child(words)
    };
    div()
        .absolute()
        .inset_0()
        .child(
            div()
                .absolute()
                .size(px(40.0))
                .rounded(px(radius::ROW))
                .bg(p.accent),
        )
        .child(line(1.0, "node_modules", true).left(px(52.0)))
        .child(line(21.0, "2.3 GB in 41 208 files", false).left(px(52.0)))
        .child(line(
            52.0,
            "Last changed 14 days ago, never opened since.",
            false,
        ))
        .child(line(
            72.0,
            "Safe to delete: restored by npm install.",
            false,
        ))
}

pub fn page(lab: &Lab, p: Palette, cx: &mut Context<Lab>) -> Div {
    let now = lab.now();
    let more = &lab.more;
    let accent = Spectrum::tone(p.accent);
    let toggle = |id: &'static str,
                  label: &'static str,
                  pick: fn(&mut More) -> &mut Switch,
                  cx: &mut Context<Lab>| {
        button(id, label, true).on_click(cx.listener(move |lab, _: &ClickEvent, _, cx| {
            let now = lab.now();
            pick(&mut lab.more).toggle(now);
            cx.notify();
        }))
    };
    let hidden = 1.0 - more.loaded.shown(now, RESOLVE_TIME);
    let loading = div()
        .flex()
        .items_center()
        .gap(px(32.0))
        .child(
            div()
                .relative()
                .w(px(CARD.0))
                .h(px(CARD.1))
                .text_size(px(text::SMALL))
                .child(loaded_content(&p))
                .children(cover(hidden, p.canvas, accent, &more.surfaces[0]))
                .children(skeleton(
                    hidden,
                    now,
                    &BARS,
                    Spectrum::ink(p.text_dim),
                    &more.surfaces[1],
                )),
        )
        .child(toggle(
            "more-load",
            if more.loaded.on { "Unload" } else { "Load" },
            |m| &mut m.loaded,
            cx,
        ));
    let toast = div()
        .flex()
        .items_center()
        .gap(px(32.0))
        .child(
            div()
                .relative()
                .w(px(CARD.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(space::ITEM_Y))
                        .m(px(1.0))
                        .p(px(space::INSET_PAD))
                        .rounded(px(radius::CARD))
                        .bg(p.panel)
                        .border_1()
                        .border_color(p.line)
                        .child(
                            div()
                                .font_weight(theme::STRONG)
                                .text_color(p.text_strong)
                                .child("Take saved"),
                        )
                        .child(div().text_color(p.text_dim).child("take-07.wav · 23 MB")),
                )
                .children(cover(
                    1.0 - more.toast.shown(now, RESOLVE_TIME),
                    p.canvas,
                    accent,
                    &more.surfaces[2],
                )),
        )
        .child(toggle(
            "more-toast",
            if more.toast.on {
                "Dismiss"
            } else {
                "Show toast"
            },
            |m| &mut m.toast,
            cx,
        ));
    let rows = div()
        .flex()
        .flex_col()
        .w(px(CARD.0))
        .children((0..ROWS.len()).map(|i| {
            div()
                .id(("more-row", i))
                .relative()
                .flex()
                .items_center()
                .h(px(space::CONTROL_HEIGHT))
                .px(px(space::INSET_PAD))
                .rounded(px(radius::ROW))
                .cursor_pointer()
                .when(more.selected == i, |row| {
                    row.bg(p.raised).text_color(p.text_strong)
                })
                .child(ROWS[i])
                .children(more.ripples[i].layer(now, radius::ROW, accent, &more.surfaces[3 + i]))
                .on_click(cx.listener(move |lab, e: &ClickEvent, _, cx| {
                    let now = lab.now();
                    lab.more.selected = i;
                    lab.more.ripples[i].play(e.position(), now);
                    cx.notify();
                }))
        }));
    div()
        .flex()
        .flex_col()
        .gap(px(32.0))
        .p(px(32.0))
        .child(block(
            &p,
            "Skeleton to content",
            "While loading, placeholder bars shimmer in dither; when the data lands the content resolves along a front.",
            loading,
        ))
        .child(block(&p, "Resolve in, dissolve out", "A toast appears out of the dither and leaves the same way.", toast))
        .child(block(&p, "Selection ripple", "Click a row: a small ripple leaves the point you clicked and fades within a short reach.", rows))
}
