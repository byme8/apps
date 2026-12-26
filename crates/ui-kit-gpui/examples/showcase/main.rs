#![windows_subsystem = "windows"]

#[allow(dead_code, unused_imports)]
mod app_theme;
mod colour;
mod commit_graph_demo;
mod components;
mod contrast;
mod controls;
mod data;
mod diff_demo;
mod dither_demo;
mod drag_demo;
mod expander_demo;
mod filter_demo;
mod markdown_demo;
mod menu_demo;
mod multiline_demo;
mod page;
mod patterns;
mod split_demo;
mod syntax_demo;
mod tabs_demo;
mod tokens;
mod window_frame;

use std::time::Instant;

use gpui::{
    AnyElement, App, AppContext, Bounds, ClickEvent, Context, FocusHandle, KeyDownEvent,
    ScrollHandle, SharedString, Subscription, Window, div, prelude::*, px, size,
};
use ui_kit_gpui::appearance_store;
use ui_kit_gpui::chrome::{self, TitleBarState};
use ui_kit_gpui::dialog::{SelectRadio, on_select, radio, radio_group};
use ui_kit_gpui::dialog_focus::DialogFocus;
use ui_kit_gpui::focus::{TAB_ORDER_CONTEXT, focus_home, tab_order};
use ui_kit_gpui::inspect::{self, DevView};
use ui_kit_gpui::motion::Tween;
use ui_kit_gpui::theme::{self, Appearance, ModeKind, palette, radius, space, text};
use ui_kit_gpui::widgets::labelled;

const NAV_WIDTH: f32 = 210.0;
const NAV_ROW: f32 = 30.0;
const HIGHLIGHT_TIME: f64 = 0.08;
const SCROLL_STEP: f32 = 60.0;
const APPEARANCES: [(Appearance, &str); 3] = [
    (Appearance::System, "System"),
    (Appearance::Light, "Light"),
    (Appearance::Dark, "Dark"),
];

fn next_appearance(a: Appearance) -> Appearance {
    match a {
        Appearance::System => Appearance::Light,
        Appearance::Light => Appearance::Dark,
        Appearance::Dark => Appearance::System,
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Section {
    Colour,
    Contrast,
    Type,
    Spacing,
    Shape,
    Buttons,
    Toolbar,
    Toggles,
    Fields,
    Menu,
    Values,
    Icons,
    Legend,
    Table,
    Rail,
    Graphs,
    Scrollbar,
    Motion,
    Dither,
    Columns,
    Dialog,
    TitleBar,
    Syntax,
    CommitGraph,
    Diff,
    Split,
    Expander,
    Tabs,
    Drag,
    FilterList,
    Markdown,
}

impl Section {
    const ALL: [Section; 31] = [
        Section::Colour,
        Section::Contrast,
        Section::Type,
        Section::Spacing,
        Section::Shape,
        Section::Syntax,
        Section::Buttons,
        Section::Toolbar,
        Section::Toggles,
        Section::Fields,
        Section::Menu,
        Section::Values,
        Section::Icons,
        Section::Legend,
        Section::Table,
        Section::FilterList,
        Section::Rail,
        Section::Graphs,
        Section::Scrollbar,
        Section::Motion,
        Section::Dither,
        Section::CommitGraph,
        Section::Diff,
        Section::Markdown,
        Section::Split,
        Section::Expander,
        Section::Tabs,
        Section::Drag,
        Section::Columns,
        Section::Dialog,
        Section::TitleBar,
    ];

    fn name(self) -> &'static str {
        match self {
            Section::Colour => "Colour",
            Section::Contrast => "Contrast",
            Section::Type => "Typography",
            Section::Spacing => "Spacing",
            Section::Shape => "Shape and stroke",
            Section::Buttons => "Buttons",
            Section::Toolbar => "Toolbar and icon buttons",
            Section::Toggles => "Checkbox and radio",
            Section::Fields => "Text and number fields",
            Section::Menu => "Menu",
            Section::Values => "Values and meters",
            Section::Icons => "Icons",
            Section::Legend => "Key legend and tooltip",
            Section::Table => "Tree table",
            Section::Rail => "Rail",
            Section::Graphs => "Graphs",
            Section::Scrollbar => "Scrollbar",
            Section::Motion => "Motion",
            Section::Dither => "Dither motion",
            Section::Columns => "Column and row",
            Section::Dialog => "Confirmation dialog",
            Section::TitleBar => "Title bar",
            Section::Syntax => "Syntax colours",
            Section::CommitGraph => "Commit graph",
            Section::Diff => "Diff view",
            Section::Split => "Split pane",
            Section::Expander => "Expander stack",
            Section::Tabs => "Tab strip",
            Section::Drag => "Drag",
            Section::FilterList => "Filter list and status cell",
            Section::Markdown => "Markdown text",
        }
    }

    fn from_arg(arg: &str) -> Option<Section> {
        Section::ALL.into_iter().find(|s| {
            s.name()
                .split_whitespace()
                .next()
                .is_some_and(|w| w.eq_ignore_ascii_case(arg))
        })
    }

    fn group(self) -> &'static str {
        match self {
            Section::Colour
            | Section::Contrast
            | Section::Type
            | Section::Spacing
            | Section::Shape
            | Section::Syntax => "Tokens",
            Section::Columns | Section::Dialog | Section::TitleBar => "Patterns",
            _ => "Components",
        }
    }
}

pub struct Showcase {
    pub section: Section,
    pub focus: FocusHandle,
    pub dialog_focus: DialogFocus,
    title_bar: TitleBarState,
    nav: Tween,
    clock: Instant,
    pub columns: patterns::ColumnDemo,
    pub dialog: patterns::DialogDemo,
    pub motion: patterns::MotionDemo,
    pub controls: controls::ControlsDemo,
    pub menu: menu_demo::MenuDemo,
    pub data: data::DataDemo,
    pub commit_graph: commit_graph_demo::Demo,
    pub diff: diff_demo::Demo,
    pub markdown: markdown_demo::Demo,
    pub split: split_demo::Demo,
    pub expander: expander_demo::Demo,
    pub tabs: tabs_demo::Demo,
    pub drag: drag_demo::Demo,
    pub filter: filter_demo::Demo,
    pub dither: dither_demo::Demo,
    pub syntax: syntax_demo::Demo,
    pub scroll: ScrollHandle,
    dev_view: DevView,
    _system_appearance: Subscription,
}

impl Showcase {
    fn new(section: Section, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let controls = controls::ControlsDemo::new(window, cx);
        let filter = filter_demo::Demo::new(window, cx);
        let focus = cx.focus_handle();
        if section == Section::FilterList {
            let list = filter.branches.clone();
            list.update(cx, |list, cx| list.focus(window, cx));
        } else if section == Section::Fields {
            let name = controls.name.clone();
            name.update(cx, |field, cx| field.focus(window, cx));
        } else {
            window.focus(&focus, cx);
        }
        Self {
            controls,
            section,
            focus,
            dialog_focus: DialogFocus::new(cx),
            title_bar: TitleBarState::default(),
            nav: Tween::new(0.0, HIGHLIGHT_TIME),
            clock: Instant::now(),
            columns: patterns::ColumnDemo::default(),
            dialog: patterns::DialogDemo::default(),
            motion: patterns::MotionDemo::default(),
            menu: menu_demo::MenuDemo::default(),
            data: data::DataDemo::default(),
            commit_graph: commit_graph_demo::Demo::default(),
            diff: diff_demo::Demo::default(),
            markdown: markdown_demo::Demo::default(),
            split: split_demo::Demo::default(),
            expander: expander_demo::Demo::default(),
            tabs: tabs_demo::Demo::default(),
            drag: drag_demo::Demo::default(),
            filter,
            dither: dither_demo::Demo::new(),
            syntax: syntax_demo::Demo,
            scroll: ScrollHandle::new(),
            dev_view: DevView::from_env(),
            _system_appearance: ui_kit_gpui::frame::follow(window, cx),
        }
    }

    pub fn now(&self) -> f64 {
        self.clock.elapsed().as_secs_f64()
    }

    fn key_down(&mut self, e: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match (self.section, e.keystroke.key.as_str()) {
            (_, "f12") => {
                self.dev_view = self.dev_view.next();
                cx.notify();
            }
            (Section::Menu, "m") if self.menu.open.is_none() => {
                menu_demo::open_by_key(self, window, cx)
            }
            (Section::Menu, "b") if self.menu.open.is_none() => {
                menu_demo::open_below_button(self, window, cx)
            }
            (section, "l")
                if !matches!(section, Section::Fields | Section::FilterList)
                    && self.menu.open.is_none()
                    && !e.keystroke.modifiers.modified() =>
            {
                appearance_store::apply(next_appearance(theme::appearance()), cx);
                cx.notify();
            }
            (Section::Scrollbar, "down") => {
                let mut offset = self.scroll.offset();
                offset.y = (offset.y - px(SCROLL_STEP)).max(-self.scroll.max_offset().y);
                self.scroll.set_offset(offset);
                cx.notify();
            }
            _ => {}
        }
    }

    fn nav(
        &mut self,
        header: Option<AnyElement>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = palette();
        let now = self.now();
        let index = Section::ALL
            .iter()
            .position(|s| *s == self.section)
            .unwrap_or(0);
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
                .when(!current, |d| {
                    d.hover(move |s| s.bg(p.control_hover).text_color(p.text_strong))
                })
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
        let body = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap(px(space::ITEM_Y))
            .p(px(space::MENU_MARGIN + 4.0))
            .when(header.is_some(), |d| d.pt_0())
            .child(
                div()
                    .id("nav-list")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(div().relative().child(marker).child(list)),
            )
            .child(Self::appearance_picker(cx));
        div()
            .flex_none()
            .flex()
            .flex_col()
            .w(px(NAV_WIDTH))
            .h_full()
            .bg(p.sidebar)
            .border_r_1()
            .border_color(p.line)
            .children(header)
            .child(body)
            .into_any_element()
    }

    fn appearance_picker(cx: &mut Context<Self>) -> AnyElement {
        let p = palette();
        let chosen = theme::appearance();
        let mut radios = radio_group("appearance", "Appearance")
            .flex()
            .flex_col()
            .gap(px(2.0));
        for (i, (appearance, name)) in APPEARANCES.into_iter().enumerate() {
            radios = radios.child(on_select(
                radio(format!("appearance-{i}"), name, chosen == appearance),
                cx.listener(move |_, _: &SelectRadio, _, cx| {
                    appearance_store::apply(appearance, cx);
                    cx.notify();
                }),
            ));
        }
        div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .pt(px(space::ITEM_Y))
            .px(px(space::BUTTON_PAD_X))
            .border_t_1()
            .border_color(p.line)
            .child(
                div()
                    .text_size(px(text::SMALL))
                    .text_color(p.text_dim)
                    .child("Appearance · L"),
            )
            .child(radios)
            .into_any_element()
    }
}

impl Render for Showcase {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        inspect::begin_frame(self.dev_view != DevView::Off, cx);
        let p = palette();
        let font: SharedString = theme::fonts(cx).body.clone();
        let content = chrome::title_content()
            .child(
                div()
                    .font_weight(theme::STRONG)
                    .text_color(p.text_strong)
                    .child("UI kit"),
            )
            .child(div().text_color(p.text_dim).child(match theme::mode() {
                ModeKind::Dark => "ui-kit-gpui · Clean palette, dark",
                ModeKind::Light => "ui-kit-gpui · Clean palette, light",
            }));
        let classic = window_frame::classic();
        let header = (!classic).then(|| window_frame::sidebar_header(&self.title_bar, cx));
        let nav = self.nav(header, window, cx);
        let body = match self.section {
            Section::Colour => colour::colour(),
            Section::Contrast => contrast::contrast(),
            Section::Type => tokens::typography(),
            Section::Spacing => tokens::spacing(),
            Section::Shape => tokens::shape(),
            Section::Buttons => components::buttons(),
            Section::Toolbar => controls::toolbar(),
            Section::Toggles => controls::toggles(self, cx),
            Section::Fields => controls::fields(self),
            Section::Menu => menu_demo::menu_page(self, cx),
            Section::Values => components::values(),
            Section::Icons => components::icons(cx),
            Section::Legend => components::legend(),
            Section::Table => data::table_page(self, cx),
            Section::Rail => data::rail_page(self, cx),
            Section::Graphs => data::graphs_page(self, window, cx),
            Section::Scrollbar => data::scrollbar_page(self),
            Section::Motion => patterns::motion(self, window, cx),
            Section::Dither => dither_demo::page_view(self, window, cx),
            Section::Columns => patterns::columns(self, window, cx),
            Section::Dialog => patterns::dialog_page(self, cx),
            Section::TitleBar if classic => patterns::title_bar_page(),
            Section::TitleBar => window_frame::title_bar_page(&self.title_bar),
            Section::Syntax => syntax_demo::page_view(self, window, cx),
            Section::CommitGraph => commit_graph_demo::page_view(self, window, cx),
            Section::Diff => diff_demo::page_view(self, window, cx),
            Section::Markdown => markdown_demo::page_view(self, window, cx),
            Section::Split => split_demo::page_view(self, window, cx),
            Section::Expander => expander_demo::page_view(self, window, cx),
            Section::Tabs => tabs_demo::page_view(self, window, cx),
            Section::Drag => drag_demo::page_view(self, window, cx),
            Section::FilterList => filter_demo::page_view(self, window, cx),
        };
        let overlay = patterns::dialog_overlay(self, window, cx);
        let root = div().id("showcase").key_context(TAB_ORDER_CONTEXT);
        focus_home(tab_order(root), &self.focus)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(p.canvas)
            .font_family(font)
            .text_size(px(text::BODY))
            .text_color(p.text)
            .when(classic, |d| {
                d.child(chrome::title_bar(content, &self.title_bar, window))
            })
            .child(
                div().flex().flex_1().min_h_0().child(nav).child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .when(!classic, |d| {
                            d.child(window_frame::content_row(
                                self.section,
                                &self.title_bar,
                                window,
                            ))
                        })
                        .child(
                            div()
                                .id("page")
                                .flex_1()
                                .min_h_0()
                                .overflow_y_scroll()
                                .child(body),
                        ),
                ),
            )
            .children(overlay)
            .child(chrome::window_edges(window))
            .child(inspect::overlay(self.dev_view, cx))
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
            chrome::window_options("UI kit showcase", bounds, size(px(800.0), px(500.0))),
            |window, cx| cx.new(|cx| Showcase::new(section, window, cx)),
        )
        .unwrap();
        cx.activate(true);
    });
}
