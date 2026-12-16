mod appearance;
mod key_record;
mod keys_section;
pub mod sample;
mod syntax_section;

use std::rc::Rc;

use gpui::{
    App, AppContext, Bounds, Context, Entity, FocusHandle, Global, IntoElement, Render,
    ScrollHandle, SharedString, Subscription, Window, WindowHandle, div, prelude::*, px, size,
};
use ui_kit_gpui::chrome::TitleBarState;
use ui_kit_gpui::inspect::{self, InspectExt};
use ui_kit_gpui::settings_nav::{NavList, frame_with_nav};
use ui_kit_gpui::settings_page::{Frame, page};
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};
use ui_kit_gpui::theme::palette;

const WIDTH: f32 = 960.0;
const HEIGHT: f32 = 720.0;
const MIN_WIDTH: f32 = 720.0;
const MIN_HEIGHT: f32 = 420.0;
const TITLE: &str = "Git Settings";
const APP_NAME: &str = "Git";

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Appearance,
    Syntax,
    Keys,
}

impl Page {
    const ALL: [Page; 3] = [Page::Appearance, Page::Syntax, Page::Keys];
    const NAV: [(&'static str, &'static str); 3] = [
        ("appearance", "Appearance"),
        ("syntax", "Syntax colours"),
        ("keys", "Key bindings"),
    ];

    fn index(self) -> usize {
        self as usize
    }

    fn id(self) -> &'static str {
        Self::NAV[self.index()].0
    }

    fn from_id(id: &str) -> Option<Page> {
        Self::ALL.into_iter().find(|p| p.id() == id)
    }
}

struct OpenSettings(WindowHandle<SettingsWindow>);

impl Global for OpenSettings {}

#[derive(Default)]
struct LastPage(Page);

impl Global for LastPage {}

pub struct SettingsWindow {
    title: TitleBarState,
    focus: FocusHandle,
    nav_focus: FocusHandle,
    page: Page,
    scrolls: [ScrollHandle; 3],
    note: Option<SharedString>,
    samples: [sample::Sample; 2],
    used: sample::Emitted,
    filter: Entity<TextField>,
    record: Option<key_record::Recording>,
    _observers: Vec<Subscription>,
}

impl SettingsWindow {
    fn new(page: Page, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let filter = cx.new(|cx| TextField::new(cx).with_placeholder("Search actions or keys"));
        let filtered = cx.subscribe(&filter, |_, _, _: &TextFieldEvent, cx| cx.notify());
        let blurred = cx.observe_window_activation(window, |s, window, cx| {
            if !window.is_window_active() {
                s.stop_record(cx);
            }
        });
        SettingsWindow {
            title: TitleBarState::default(),
            focus: cx.focus_handle(),
            nav_focus: cx.focus_handle(),
            page,
            scrolls: Default::default(),
            note: None,
            samples: sample::samples(),
            used: sample::emitted(),
            filter,
            record: None,
            _observers: vec![ui_kit_gpui::frame::follow(window, cx), filtered, blurred],
        }
    }

    fn show(&mut self, page: Page, cx: &mut Context<Self>) {
        if self.page != page {
            self.stop_record(cx);
        }
        self.page = page;
        cx.set_global(LastPage(page));
        cx.notify();
    }

    fn body(&mut self, cx: &mut Context<Self>) -> gpui::AnyElement {
        match self.page {
            Page::Appearance => self.appearance_section(cx).inspect_as("appearance"),
            Page::Syntax => self.syntax_section(cx).inspect_as("syntax colours"),
            Page::Keys => self.keys_section(cx).inspect_as("key bindings"),
        }
        .into_any_element()
    }
}

impl Render for SettingsWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        inspect::begin_frame(false, cx);
        let body = page()
            .children(
                self.note
                    .clone()
                    .map(|n| div().text_color(palette().danger_text).child(n)),
            )
            .child(self.body(cx));
        let this = cx.entity().downgrade();
        let nav = NavList {
            items: &Page::NAV,
            selected: self.page.id(),
            focus: &self.nav_focus,
            on_select: Rc::new(move |id, _, cx| {
                if let Some(page) = Page::from_id(id) {
                    let _ = this.update(cx, |s, cx| s.show(page, cx));
                }
            }),
        };
        let f = Frame {
            title: &self.title,
            glyph: super::title::APP_GLYPH,
            app_name: APP_NAME,
            focus: &self.focus,
            scroll: &self.scrolls[self.page.index()],
        };
        frame_with_nav(window, f, nav, body, Vec::new(), cx)
    }
}

pub fn open(cx: &mut App) {
    open_on(None, cx);
}

pub fn open_on(page: Option<Page>, cx: &mut App) {
    if let Some(OpenSettings(handle)) = cx.try_global::<OpenSettings>()
        && let handle = *handle
        && handle
            .update(cx, |s, window, cx| {
                if let Some(page) = page {
                    s.show(page, cx);
                }
                window.activate_window();
            })
            .is_ok()
    {
        cx.activate(true);
        return;
    }
    let page = page.unwrap_or_else(|| cx.try_global::<LastPage>().map(|l| l.0).unwrap_or_default());
    cx.set_global(LastPage(page));
    let bounds = Bounds::centered(None, size(px(WIDTH), px(HEIGHT)), cx);
    let options =
        ui_kit_gpui::chrome::window_options(TITLE, bounds, size(px(MIN_WIDTH), px(MIN_HEIGHT)));
    let Ok(handle) = cx.open_window(options, |window, cx| {
        cx.new(|cx| SettingsWindow::new(page, window, cx))
    }) else {
        return;
    };
    cx.set_global(OpenSettings(handle));
    let _ = handle.update(cx, |_, window, _| window.activate_window());
    cx.activate(true);
}
