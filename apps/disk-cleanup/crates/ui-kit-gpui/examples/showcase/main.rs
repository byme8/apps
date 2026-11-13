#![windows_subsystem = "windows"]

#[allow(dead_code, unused_imports)]
#[path = "../../../../src/theme.rs"]
mod app_theme;
mod components;
mod controls;
mod page;
mod patterns;
mod tokens;

use std::time::Instant;

use gpui::{
    AnyElement, App, AppContext, Bounds, ClickEvent, Context, SharedString, TitlebarOptions, Window,
    WindowBounds, WindowDecorations, WindowOptions, div, prelude::*, px, size,
};
use ui_kit_gpui::chrome::{self, TitleBarState};
use ui_kit_gpui::motion::Tween;
use ui_kit_gpui::theme::{self, palette, radius, space, text};
use ui_kit_gpui::widgets::labelled;

const NAV_WIDTH: f32 = 210.0;
const NAV_ROW: f32 = 30.0;
const HIGHLIGHT_TIME: f64 = 0.08;

#[derive(Clone, Copy, PartialEq)]
pub enum Section {
    Colour,
    Type,
    Shape,
    Buttons,
    Values,
    Icons,
    Legend,
    Controls,
    Motion,
    Columns,
    Dialog,
    TitleBar,
}

impl Section {
    const ALL: [Section; 12] = [
        Section::Colour,
        Section::Type,
        Section::Shape,
        Section::Buttons,
        Section::Values,
        Section::Icons,
        Section::Legend,
        Section::Controls,
        Section::Motion,
        Section::Columns,
        Section::Dialog,
        Section::TitleBar,
    ];

    fn name(self) -> &'static str {
        match self {
            Section::Colour => "Colour",
            Section::Type => "Typography",
            Section::Shape => "Spacing and shape",
            Section::Buttons => "Buttons",
            Section::Values => "Values and meters",
            Section::Icons => "Icons",
            Section::Legend => "Key legend and tooltip",
            Section::Controls => "Controls",
            Section::Motion => "Motion",
            Section::Columns => "Column and row",
            Section::Dialog => "Confirmation dialog",
            Section::TitleBar => "Title bar",
        }
    }

    fn from_arg(arg: &str) -> Option<Section> {
        Section::ALL
            .into_iter()
            .find(|s| s.name().split_whitespace().next().is_some_and(|w| w.eq_ignore_ascii_case(arg)))
    }

    fn group(self) -> &'static str {
        match self {
            Section::Colour | Section::Type | Section::Shape => "Tokens",
            Section::Columns | Section::Dialog | Section::TitleBar => "Patterns",
            _ => "Components",
        }
    }
}

pub struct Showcase {
    pub section: Section,
    title_bar: TitleBarState,
    nav: Tween,
    clock: Instant,
    pub columns: patterns::ColumnDemo,
    pub dialog: patterns::DialogDemo,
    pub motion: patterns::MotionDemo,
    pub controls: controls::ControlsDemo,
}

impl Showcase {
    fn new(section: Section, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let controls = controls::ControlsDemo::new(window, cx);
        if section == Section::Controls {
            let name = controls.name.clone();
            name.update(cx, |field, cx| field.focus(window, cx));
        }
        Self {
            controls,
            section,
            title_bar: TitleBarState::default(),
            nav: Tween::new(0.0, HIGHLIGHT_TIME),
            clock: Instant::now(),
            columns: patterns::ColumnDemo::default(),
            dialog: patterns::DialogDemo::default(),
            motion: patterns::MotionDemo::default(),
        }
    }

    pub fn now(&self) -> f64 {
        self.clock.elapsed().as_secs_f64()
    }

    fn nav(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let p = palette();
        let now = self.now();
        let index = Section::ALL.iter().position(|s| *s == self.section).unwrap_or(0);
        self.nav.set(index as f64, now);
        if self.nav.moving(now) {
            window.request_animation_frame();
        }
        let highlight = self.nav.value(now) as f32;
        let mut list = div().relative().flex().flex_col();
        let mut offset = 0.0;
        let mut group = "";
        let mut tops = Vec::new();
        for (i, section) in Section::ALL.into_iter().enumerate() {
            if section.group() != group {
                group = section.group();
                list = list.child(
                    div()
                        .h(px(NAV_ROW))
                        .pt(px(10.0))
                        .px(px(space::BUTTON_PAD_X))
                        .text_size(px(text::SMALL))
                        .text_color(p.text_dim)
                        .child(group),
                );
                offset += NAV_ROW;
            }
            tops.push(offset);
            let current = section == self.section;
            let item = div()
                .id(("nav", i))
                .relative()
                .flex()
                .items_center()
                .h(px(NAV_ROW))
                .px(px(space::BUTTON_PAD_X))
                .rounded(px(radius::BUTTON))
                .cursor_pointer()
                .text_color(if current { p.text_strong } else { p.text })
                .when(!current, |d| d.hover(move |s| s.bg(p.raised).text_color(p.text_strong)))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.section = section;
                    cx.notify();
                }))
                .child(section.name());
            list = list.child(labelled(item, section.name()));
            offset += NAV_ROW;
        }
        let lo = highlight.floor() as usize;
        let hi = (lo + 1).min(tops.len() - 1);
        let t = highlight - lo as f32;
        let y = tops[lo] + (tops[hi] - tops[lo]) * t;
        let marker = div()
            .absolute()
            .left_0()
            .right_0()
            .top(px(y))
            .h(px(NAV_ROW))
            .rounded(px(radius::BUTTON))
            .bg(p.select);
        div()
            .flex_none()
            .w(px(NAV_WIDTH))
            .h_full()
            .p(px(space::MENU_MARGIN + 4.0))
            .bg(p.panel)
            .border_r_1()
            .border_color(p.line)
            .child(div().relative().child(marker).child(list))
            .into_any_element()
    }
}

impl Render for Showcase {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = palette();
        let font: SharedString = theme::fonts(cx).body.clone();
        let content = chrome::title_content()
            .child(
                div()
                    .font_weight(theme::STRONG)
                    .text_color(p.text_strong)
                    .child("UI kit"),
            )
            .child(div().text_color(p.text_dim).child("ui-kit-gpui · Disk Cleanup palette"));
        let nav = self.nav(window, cx);
        let body = match self.section {
            Section::Colour => tokens::colour(),
            Section::Type => tokens::typography(),
            Section::Shape => tokens::shape(),
            Section::Buttons => components::buttons(),
            Section::Values => components::values(),
            Section::Icons => components::icons(cx),
            Section::Legend => components::legend(),
            Section::Controls => controls::controls(self, cx),
            Section::Motion => patterns::motion(self, window, cx),
            Section::Columns => patterns::columns(self, window, cx),
            Section::Dialog => patterns::dialog_page(self, cx),
            Section::TitleBar => patterns::title_bar_page(),
        };
        let overlay = patterns::dialog_overlay(self, window, cx);
        div()
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(p.canvas)
            .font_family(font)
            .text_size(px(text::BODY))
            .text_color(p.text)
            .child(chrome::title_bar(content, &self.title_bar, window))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(nav)
                    .child(
                        div()
                            .id("page")
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_y_scroll()
                            .child(body),
                    ),
            )
            .children(overlay)
            .child(chrome::window_edges(window))
    }
}

fn main() {
    let section = std::env::args()
        .nth(1)
        .and_then(|a| Section::from_arg(&a))
        .unwrap_or(Section::Colour);
    gpui_platform::application().run(move |cx: &mut App| {
        app_theme::install(cx);
        ui_kit_gpui::bind_keys(cx);
        let bounds = Bounds::centered(None, size(px(1240.0), px(820.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("UI kit showcase".into()),
                    appears_transparent: true,
                    traffic_light_position: None,
                }),
                window_decorations: Some(WindowDecorations::Client),
                app_owns_titlebar_drag: true,
                window_min_size: Some(size(px(800.0), px(500.0))),
                ..Default::default()
            },
            |window, cx| cx.new(|cx| Showcase::new(section, window, cx)),
        )
        .unwrap();
        cx.activate(true);
    });
}
