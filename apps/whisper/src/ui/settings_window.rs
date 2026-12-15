use std::time::Instant;

use gpui::{
    App, AppContext, Bounds, Context, Div, Entity, FocusHandle, Global, IntoElement, Render,
    ScrollHandle, SharedString, Subscription, Window, WindowHandle, div, prelude::*, px, size,
};
use ui_kit_gpui::chrome::{
    TitleBarState, app_mark, breadcrumb, leading_inset, top_row, window_controls, window_edges,
};
use ui_kit_gpui::focus::focus_home;
use ui_kit_gpui::glyph;
use ui_kit_gpui::inspect::{self, InspectExt};
use ui_kit_gpui::menu::ContextMenu;
use ui_kit_gpui::scrollbar::scrollbar;
use ui_kit_gpui::snapshot;
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};
use ui_kit_gpui::theme::{STRONG, fonts, palette, radius, space, text};

use crate::language::Language;
use crate::model::{AppModel, UiCommand};
use crate::settings::AppSettings;

const WIDTH: f32 = 760.0;
const HEIGHT: f32 = 720.0;
const MIN_WIDTH: f32 = 560.0;
const MIN_HEIGHT: f32 = 420.0;
const TITLE: &str = "NoBS Whisper Settings";
const APP_NAME: &str = "Whisper";
const PAGE_NAME: &str = "Settings";
const PAGE_PAD: f32 = 24.0;
const PAGE_MAX: f32 = 760.0;
const SECTION_GAP: f32 = 28.0;
pub const ROW_HEIGHT: f32 = 42.0;
pub const CELL_PAD: f32 = 12.0;

struct OpenSettings(WindowHandle<SettingsWindow>);

impl Global for OpenSettings {}

pub struct SettingsWindow {
    pub model: Entity<AppModel>,
    title: TitleBarState,
    focus: FocusHandle,
    scroll: ScrollHandle,
    pub started: Instant,
    pub new_terms: [Entity<TextField>; 2],
    pub hotkey_menu: Option<(Entity<ContextMenu>, Subscription)>,
    pub note: Option<SharedString>,
    pub observers: Vec<Subscription>,
}

impl SettingsWindow {
    pub fn new(model: Entity<AppModel>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let new_terms = Language::ALL.map(|language| {
            cx.new(|cx| {
                TextField::new(cx)
                    .with_placeholder("Add a term")
                    .with_label(format!("New {} term", language.display_name()))
            })
        });
        let mut observers = vec![
            cx.observe(&model, |_, _, cx| cx.notify()),
            ui_kit_gpui::frame::follow(window, cx),
        ];
        for (field, language) in new_terms.iter().zip(Language::ALL) {
            observers.push(cx.subscribe(
                field,
                move |this: &mut Self, _, event: &TextFieldEvent, cx| {
                    if *event == TextFieldEvent::Submit {
                        this.add_term(language, cx);
                    }
                },
            ));
        }
        SettingsWindow {
            model,
            title: TitleBarState::default(),
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            started: Instant::now(),
            new_terms,
            hotkey_menu: None,
            note: None,
            observers,
        }
    }

    pub fn emit(&self, command: UiCommand, cx: &mut App) {
        self.model.update(cx, |_, cx| cx.emit(command));
    }

    pub fn change_settings(&self, cx: &mut App, change: impl FnOnce(&mut AppSettings)) {
        let mut settings = self.model.read(cx).settings.clone();
        change(&mut settings);
        self.emit(UiCommand::UpdateSettings(settings), cx);
    }

    fn page(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let p = palette();
        let notice = self.model.read(cx).notice.clone();
        div()
            .flex()
            .flex_col()
            .gap(px(SECTION_GAP))
            .w_full()
            .max_w(px(PAGE_MAX))
            .mx_auto()
            .p(px(PAGE_PAD))
            .children(notice.map(|n| div().text_color(p.danger_text).child(n)))
            .child(self.model_section(window, cx).inspect_as("models"))
            .child(self.keys_section(cx).inspect_as("keys"))
            .child(self.devices_section(cx).inspect_as("devices"))
            .child(self.listening_section(cx).inspect_as("listening"))
            .child(self.permissions_section(cx).inspect_as("permissions"))
    }
}

pub fn section(title: &str, aside: Option<Div>) -> Div {
    let head = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(CELL_PAD))
        .mb(px(10.0))
        .child(
            div()
                .text_size(px(text::SECTION))
                .font_weight(STRONG)
                .text_color(palette().text_strong)
                .child(SharedString::from(title.to_owned())),
        )
        .children(aside);
    div().flex().flex_col().child(head)
}

pub fn card() -> Div {
    let p = palette();
    div()
        .flex()
        .flex_col()
        .rounded(px(radius::CARD))
        .border_1()
        .border_color(p.line)
        .bg(p.panel)
        .overflow_hidden()
}

pub fn row(first: bool) -> Div {
    let r = div()
        .flex()
        .items_center()
        .gap(px(CELL_PAD))
        .min_h(px(ROW_HEIGHT))
        .px(px(CELL_PAD));
    if first {
        r
    } else {
        r.border_t_1().border_color(palette().line)
    }
}

pub fn dim(label: impl Into<SharedString>) -> Div {
    div().text_color(palette().text_dim).child(label.into())
}

pub fn small_dim(label: impl Into<SharedString>) -> Div {
    dim(label).text_size(px(text::SMALL))
}

impl Render for SettingsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        inspect::begin_frame(false, cx);
        let p = palette();
        let top = top_row("settings-top", &self.title)
            .pl(px(leading_inset()))
            .gap(px(space::ITEM_X * 2.0))
            .child(app_mark(glyph::MICROPHONE, APP_NAME, cx))
            .child(div().flex_1().min_w_0().child(breadcrumb(&[PAGE_NAME])))
            .child(window_controls(window, p.canvas));
        let page = div()
            .id("settings-page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(self.page(window, cx));
        focus_home(div().id("settings"), &self.focus)
            .track_focus(&self.focus)
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(p.canvas)
            .font_family(fonts(cx).body.clone())
            .text_size(px(text::BODY))
            .text_color(p.text)
            .child(top.inspect_as("title"))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(page)
                    .child(scrollbar("settings-bar", self.scroll.clone()))
                    .inspect_as("page"),
            )
            .child(window_edges(window))
            .children(self.hotkey_menu.as_ref().map(|(menu, _)| menu.clone()))
            .child(snapshot::probe())
    }
}

pub fn open_at_permissions(model: Entity<AppModel>, cx: &mut App) {
    let handle = open(model, cx);
    let _ = handle.update(cx, |this, _, cx| {
        this.scroll.scroll_to_bottom();
        cx.notify();
    });
}

pub fn open(model: Entity<AppModel>, cx: &mut App) -> WindowHandle<SettingsWindow> {
    if let Some(OpenSettings(handle)) = cx.try_global::<OpenSettings>()
        && let handle = *handle
        && handle
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
    {
        cx.activate(true);
        return handle;
    }
    let bounds = Bounds::centered(None, size(px(WIDTH), px(HEIGHT)), cx);
    let options =
        ui_kit_gpui::chrome::window_options(TITLE, bounds, size(px(MIN_WIDTH), px(MIN_HEIGHT)));
    let handle = cx
        .open_window(options, |window, cx| {
            cx.new(|cx| SettingsWindow::new(model, window, cx))
        })
        .expect("the settings window opens");
    cx.set_global(OpenSettings(handle));
    let _ = handle.update(cx, |_, window, _| window.activate_window());
    cx.activate(true);
    handle
}
