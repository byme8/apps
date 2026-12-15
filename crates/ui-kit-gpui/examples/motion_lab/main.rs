#![windows_subsystem = "windows"]

mod controls;
mod fields;
mod kit_demo;
mod more;
mod transition;

use std::time::Instant;

use gpui::{
    App, AppContext, Bounds, Context, FocusHandle, KeyDownEvent, MouseMoveEvent, Pixels, Point,
    Subscription, Window, canvas, div, prelude::*, px, size,
};
use ui_kit_gpui::chrome::{self, TitleBarState};
use ui_kit_gpui::suite;
use ui_kit_gpui::theme::{self, Appearance, ModeKind, palette, radius, space, text};

use fields::{Frame, Kind};
use gpui::{ClickEvent, Div};
use transition::Flip;
use ui_kit_gpui::dither::Surface;
use ui_kit_gpui::theme::Palette;

const TILE_HEIGHT: f32 = 280.0;
const TILES: [(Kind, &str, &str); 6] = [
    (
        Kind::Resolve,
        "Depth resolve",
        "Layers appear front to back out of the dither instead of fading. Pointer x scrubs.",
    ),
    (
        Kind::Terrain,
        "Depth ramp",
        "A height field; each depth band dithers into the next palette role. Pointer raises a hill.",
    ),
    (
        Kind::Shadow,
        "Dithered elevation",
        "Lift spreads and thins a 1-bit shadow with an accent rim. Pointer y sets the lift.",
    ),
    (
        Kind::Focus,
        "Focus plane",
        "Away from the focus depth a layer gets coarser cells and fewer of them. Pointer x moves focus.",
    ),
    (
        Kind::Graph,
        "Graph fill",
        "Area fill thins with depth below the line instead of a flat tint.",
    ),
    (
        Kind::Trail,
        "Selection trail",
        "The row highlight leaves a dithered wake while it glides.",
    ),
];

struct Lab {
    focus: FocusHandle,
    title_bar: TitleBarState,
    clock: Instant,
    frozen: Option<f64>,
    paused: Option<f64>,
    skipped: f64,
    cell: f32,
    pointer: Option<Point<Pixels>>,
    surfaces: [Surface; 6],
    page: usize,
    kit: kit_demo::Demo,
    more: more::More,
    controls: controls::Controls,
    flips: [Flip; 3],
    card_surfaces: [Surface; 3],
    last_frame: Instant,
    frame_time: f32,
    _system_appearance: Subscription,
}

impl Lab {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let frozen: Option<f64> = std::env::var("LAB_TIME").ok().and_then(|v| v.parse().ok());
        let mut flips = [Flip::default(); 3];
        let mut kit = kit_demo::Demo::default();
        if frozen.is_some() {
            for i in 0..3 {
                kit.play(i, i as f64 * 0.3, 0.0);
            }
            for (i, flip) in flips.iter_mut().enumerate() {
                let first = i as f64 * transition::STAGGER;
                flip.play(first, 0.0);
                if let Some(gap) = std::env::var("LAB_REPLAY")
                    .ok()
                    .and_then(|v| v.parse::<f64>().ok())
                {
                    flip.play(first + gap, first + gap);
                }
            }
        }
        Self {
            focus,
            title_bar: TitleBarState::default(),
            clock: Instant::now(),
            frozen,
            page: match std::env::var("LAB_PAGE").as_deref() {
                Ok("cards") => 1,
                Ok("fields") => 2,
                Ok("more") => 3,
                Ok("controls") => 4,
                _ => 0,
            },
            controls: if frozen.is_some() {
                controls::Controls::preview()
            } else {
                controls::Controls::default()
            },
            more: if frozen.is_some() {
                more::More::preview()
            } else {
                more::More::default()
            },
            kit,
            flips,
            card_surfaces: Default::default(),
            paused: None,
            skipped: 0.0,
            cell: std::env::var("LAB_CELL")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(2.0),
            pointer: frozen.map(|_| gpui::point(px(230.0), px(455.0))),
            surfaces: Default::default(),
            last_frame: Instant::now(),
            frame_time: 0.0,
            _system_appearance: ui_kit_gpui::frame::follow(window, cx),
        }
    }

    pub fn now(&self) -> f64 {
        self.frozen
            .or(self.paused)
            .unwrap_or(self.clock.elapsed().as_secs_f64() - self.skipped)
    }

    fn flip(&mut self, index: usize, delay: f64) {
        let now = self.now();
        self.flips[index].play(now + delay, now);
    }

    fn cards(&self, p: Palette, cx: &mut Context<Self>) -> Div {
        let now = self.now();
        div()
            .flex()
            .flex_1()
            .items_center()
            .justify_center()
            .gap(px(space::WINDOW_MARGIN))
            .children((0..3).map(|i| {
                transition::card(i, self.flips[i], now, self.card_surfaces[i].clone(), p).on_click(
                    cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.flip(i, 0.0);
                        cx.notify();
                    }),
                )
            }))
    }

    fn key_down(&mut self, e: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        match e.keystroke.key.as_str() {
            "space" => match self.paused.take() {
                Some(at) => self.skipped = self.clock.elapsed().as_secs_f64() - at,
                None => self.paused = Some(self.now()),
            },
            "tab" | "p" => self.page = (self.page + 1) % 5,
            "enter" => {
                let now = self.now();
                for i in 0..3 {
                    self.flip(i, i as f64 * transition::STAGGER);
                    self.kit.play(i, now + i as f64 * 0.3, now);
                }
            }
            "1" => self.cell = 1.0,
            "2" => self.cell = 2.0,
            "3" => self.cell = 3.0,
            "4" => self.cell = 4.0,
            "l" => {
                let next = match theme::mode() {
                    ModeKind::Dark => Appearance::Light,
                    ModeKind::Light => Appearance::Dark,
                };
                theme::set_appearance(next, cx);
            }
            _ => return,
        }
        cx.notify();
    }
}

fn tile(
    kind: Kind,
    name: &'static str,
    note: &'static str,
    frame: Frame,
    surface: Surface,
) -> impl IntoElement {
    let p = frame.p;
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(px(4.0))
        .child(
            div()
                .h(px(TILE_HEIGHT))
                .rounded(px(radius::ROW))
                .border_1()
                .border_color(p.line)
                .bg(p.canvas)
                .p(px(1.0))
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, (), window, _| {
                            fields::paint(kind, &surface, bounds, &frame, window)
                        },
                    )
                    .size_full(),
                ),
        )
        .child(
            div()
                .pt(px(4.0))
                .font_weight(theme::STRONG)
                .text_color(p.text_strong)
                .child(name),
        )
        .child(
            div()
                .text_size(px(text::SMALL))
                .text_color(p.text_dim)
                .child(note),
        )
}

impl Render for Lab {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *palette();
        let elapsed = self.last_frame.elapsed().as_secs_f32();
        self.last_frame = Instant::now();
        self.frame_time += (elapsed - self.frame_time) * 0.1;
        let frame = Frame {
            t: self.now(),
            cell: self.cell,
            pointer: self.pointer,
            p,
            dark: theme::mode() == ModeKind::Dark,
        };
        if self.frozen.is_none() && self.paused.is_none() {
            window.request_animation_frame();
        }
        let content = chrome::title_content()
            .child(div().font_weight(theme::STRONG).text_color(p.text_strong).child("Motion lab"))
            .child(div().text_color(p.text_dim).child(format!(
                "ordered dither · cell {} px · {:.0} fps · Tab page · Enter or click plays · Space pauses · L appearance",
                self.cell,
                1.0 / self.frame_time.max(0.001)
            )));
        let surfaces = self.surfaces.clone();
        let row = |from: usize| {
            div()
                .flex()
                .gap(px(space::WINDOW_MARGIN))
                .children((from..from + 3).map(|i| {
                    tile(
                        TILES[i].0,
                        TILES[i].1,
                        TILES[i].2,
                        frame,
                        surfaces[i].clone(),
                    )
                }))
        };
        div()
            .id("motion-lab")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, _, cx| {
                this.pointer = Some(e.position);
                cx.notify();
            }))
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(p.canvas)
            .font_family(theme::fonts(cx).body.clone())
            .text_size(px(text::BODY))
            .text_color(p.text)
            .child(chrome::title_bar(content, &self.title_bar, window))
            .child(if self.page == 0 {
                kit_demo::page(self, p, cx)
            } else if self.page == 1 {
                self.cards(p, cx)
            } else if self.page == 3 {
                more::page(self, p, cx)
            } else if self.page == 4 {
                controls::page(self, p, cx)
            } else {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(space::WINDOW_MARGIN))
                    .p(px(space::WINDOW_MARGIN))
                    .child(row(0))
                    .child(row(3))
            })
            .child(chrome::window_edges(window))
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        theme::install(cx, suite::THEME);
        let appearance = match std::env::var("SHOWCASE_MODE").as_deref() {
            Ok("light") => Appearance::Light,
            Ok("dark") => Appearance::Dark,
            _ => Appearance::System,
        };
        theme::set_appearance(appearance, cx);
        ui_kit_gpui::bind_keys(cx);
        let bounds = Bounds::centered(None, size(px(1240.0), px(900.0)), cx);
        cx.open_window(
            chrome::window_options("Motion lab", bounds, size(px(800.0), px(500.0))),
            |window, cx| cx.new(|cx| Lab::new(window, cx)),
        )
        .unwrap();
        cx.activate(true);
    });
}
