use std::time::{Duration, Instant};

use gpui::{
    Context, Entity, FocusHandle, IntoElement, Render, ScrollHandle, SharedString, Subscription,
    Window, div, prelude::*, px,
};
use ui_kit_gpui::chrome::window_edges;
use ui_kit_gpui::focus::focus_home;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::menu::ContextMenu;
use ui_kit_gpui::motion::Tween;
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};
use ui_kit_gpui::theme::{fonts, palette, text};

use crate::command_dialog::DialogSlot;
use crate::commands::Store;
use crate::item::{AudioDevice, Item};
use crate::keys::{self, KEY_CONTEXT};
use crate::launcher_boot;
use crate::launcher_status::StatusCache;

const RESCAN_AFTER: Duration = Duration::from_secs(60);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Item { item: Item, user: bool },
    Create,
    Settings,
    Path,
    Env,
    Webcam,
    Audio(AudioDevice),
}

pub struct Launcher {
    pub focus: FocusHandle,
    pub search: Entity<TextField>,
    pub apps: Vec<Item>,
    pub audio: Vec<AudioDevice>,
    pub scanned: Option<Instant>,
    pub scanning: bool,
    pub store: Entity<Store>,
    pub results: Vec<Entry>,
    pub selected: usize,
    pub scroll: ScrollHandle,
    pub note: Option<SharedString>,
    pub pending: Option<String>,
    pub form: DialogSlot,
    pub menu: Option<(Entity<ContextMenu>, Subscription)>,
    pub status: StatusCache,
    pub highlight: Tween,
    pub opened: f64,
    started: Instant,
    _search_events: Subscription,
    _frame: Subscription,
}

impl Launcher {
    pub fn new(store: Entity<Store>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        keys::bind(cx);
        let search = cx.new(|cx| {
            TextField::new(cx)
                .bare()
                .with_placeholder("Search apps and commands")
                .with_label("Search")
                .with_text(launcher_boot::query().unwrap_or_default())
        });
        let search_events = cx.subscribe_in(&search, window, Self::on_search_event);
        search.update(cx, |f, cx| f.focus(window, cx));
        let mut launcher = Self {
            focus: cx.focus_handle(),
            search,
            apps: Vec::new(),
            audio: Vec::new(),
            scanned: None,
            scanning: false,
            note: store.read(cx).load_error().map(|e| e.to_owned().into()),
            store,
            pending: None,
            results: Vec::new(),
            selected: 0,
            scroll: ScrollHandle::new(),
            form: DialogSlot::new(cx),
            menu: None,
            status: StatusCache::default(),
            highlight: Tween::new(0.0, crate::launcher_frame::GLIDE),
            opened: 0.0,
            started: Instant::now(),
            _search_events: search_events,
            _frame: ui_kit_gpui::frame::follow(window, cx),
        };
        launcher.refresh(false, cx);
        launcher.rescan(cx);
        launcher.scan_audio(cx);
        launcher_boot::apply(&mut launcher, window, cx);
        launcher
    }

    pub fn on_shown(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.menu = None;
        self.status.clear();
        self.opened = self.clock();
        let load = self.store.read(cx).load_error().map(str::to_owned);
        self.note = match (load, self.pending.take()) {
            (Some(l), Some(p)) => Some(format!("{l} {p}").into()),
            (l, p) => l.or(p).map(Into::into),
        };
        if self.form.is_open() && !launcher_boot::keep_dialog() {
            crate::command_dialog::close(self, window, cx);
        }
        let query = launcher_boot::query().unwrap_or_default();
        let dialog_open = self.form.is_open();
        self.search.update(cx, |f, cx| {
            f.set_text(query, cx);
            if !dialog_open {
                f.focus(window, cx);
            }
        });
        self.refresh(false, cx);
        if self.scanned.is_some_and(|at| at.elapsed() > RESCAN_AFTER) {
            self.rescan(cx);
        }
        self.scan_audio(cx);
        cx.notify();
    }

    pub fn hide(&mut self, window: &Window) {
        self.status.clear();
        crate::window_ctl::dismiss(window);
    }

    pub fn hide_for_own_window(&mut self, window: &Window) {
        self.status.clear();
        crate::window_ctl::hide(window);
    }

    pub fn clock(&self) -> f64 {
        match crate::fixture::active() {
            true => crate::fixture::CLOCK,
            false => self.started.elapsed().as_secs_f64(),
        }
    }

    pub fn rescan(&mut self, cx: &mut Context<Self>) {
        if crate::fixture::active() {
            self.apps = crate::fixture::apps();
            self.scanned = Some(Instant::now());
            return self.refresh(true, cx);
        }
        if std::mem::replace(&mut self.scanning, true) {
            return;
        }
        let scan = cx
            .background_executor()
            .spawn(async { crate::apps::scan() });
        cx.spawn(async move |this, cx| {
            let apps = scan.await;
            this.update(cx, |l, cx| {
                l.apps = apps;
                l.scanned = Some(Instant::now());
                l.scanning = false;
                l.refresh(true, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn on_search_event(
        &mut self,
        _: &Entity<TextField>,
        e: &TextFieldEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match e {
            TextFieldEvent::Changed => {
                self.note = None;
                self.refresh(false, cx);
                cx.notify();
            }
            TextFieldEvent::Submit => self.run_selected(window, cx),
            TextFieldEvent::Cancel => self.hide(window),
        }
    }
}

impl Render for Launcher {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ui_kit_gpui::inspect::begin_frame(false, cx);
        let p = palette();
        let dialog = crate::command_dialog_view::render(self, window, cx);
        let list = self.result_list(cx).inspect_as("results");
        if self.status.animating(self.clock()) || self.in_motion() {
            window.request_animation_frame();
        }
        let content = self
            .entrance()
            .child(self.search_bar(cx).inspect_as("search"))
            .child(list)
            .child(self.footer().inspect_as("footer"));
        focus_home(div().id("launcher"), &self.focus)
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::on_select_prev))
            .on_action(cx.listener(Self::on_select_next))
            .on_action(cx.listener(Self::on_select_first))
            .on_action(cx.listener(Self::on_select_last))
            .on_action(cx.listener(Self::on_run_selected))
            .on_action(cx.listener(|l, _: &keys::Hide, window, _| l.hide(window)))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(p.popover)
            .font_family(fonts(cx).body.clone())
            .text_size(px(text::BODY))
            .text_color(p.text)
            .child(content)
            .child(window_edges(window))
            .children(dialog)
            .children(self.menu.as_ref().map(|(menu, _)| menu.clone()))
            .child(ui_kit_gpui::snapshot::probe())
    }
}
