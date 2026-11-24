use std::time::{Duration, Instant};

use gpui::{
    Context, Entity, FocusHandle, IntoElement, Render, ScrollHandle, SharedString, Subscription,
    Window, div, prelude::*, px,
};
use ui_kit_gpui::chrome::window_edges;
use ui_kit_gpui::focus::focus_home;
use ui_kit_gpui::menu::ContextMenu;
use ui_kit_gpui::text_field::{TextField, TextFieldEvent};
use ui_kit_gpui::theme::{fonts, palette, space, text};

use crate::command_dialog::DialogSlot;
use crate::commands::Store;
use crate::item::Item;
use crate::keys::{self, KEY_CONTEXT};
use crate::launcher_boot;
use crate::launcher_status::StatusCache;

const RESCAN_AFTER: Duration = Duration::from_secs(60);
const SEARCH_PAD: f32 = 12.0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Item { item: Item, user: bool },
    Create,
    Settings,
    Path,
    Env,
}

pub struct Launcher {
    pub focus: FocusHandle,
    pub search: Entity<TextField>,
    pub apps: Vec<Item>,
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
    started: Instant,
    _search_events: Subscription,
    _frame: Subscription,
}

impl Launcher {
    pub fn new(store: Entity<Store>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        keys::bind(cx);
        let search = cx.new(|cx| {
            TextField::new(cx)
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
            started: Instant::now(),
            _search_events: search_events,
            _frame: ui_kit_gpui::frame::follow(window, cx),
        };
        launcher.refresh(false, cx);
        launcher.rescan(cx);
        launcher_boot::apply(&mut launcher, window, cx);
        launcher
    }

    pub fn on_shown(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.menu = None;
        self.status.clear();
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
        cx.notify();
    }

    pub fn hide(&mut self, window: &Window) {
        self.status.clear();
        crate::window_ctl::hide(window);
    }

    pub fn clock(&self) -> f64 {
        self.started.elapsed().as_secs_f64()
    }

    pub fn rescan(&mut self, cx: &mut Context<Self>) {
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

    fn search_bar(&self) -> impl IntoElement + use<> {
        div()
            .flex_none()
            .p(px(SEARCH_PAD))
            .border_b_1()
            .border_color(palette().line)
            .child(self.search.clone())
    }

    fn footer(&self) -> impl IntoElement + use<> {
        let p = palette();
        let (status, color) = match &self.note {
            Some(note) => (note.clone(), p.danger_text),
            None if self.scanning && self.apps.is_empty() => {
                ("Indexing apps...".into(), p.text_dim)
            }
            None => (SharedString::from(self.result_summary()), p.text_dim),
        };
        div()
            .flex_none()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(space::ITEM_X))
            .h(px(30.0))
            .px(px(SEARCH_PAD + 2.0))
            .border_t_1()
            .border_color(p.line)
            .bg(p.panel)
            .text_size(px(text::SMALL))
            .child(div().min_w_0().truncate().text_color(color).child(status))
            .child(
                div()
                    .flex_none()
                    .text_color(p.text_dim)
                    .child("Enter  Open    Esc  Close"),
            )
    }
}

impl Render for Launcher {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = palette();
        let dialog = crate::command_dialog_view::render(self, window, cx);
        let list = self.result_list(cx);
        if self.status.animating(self.clock()) {
            window.request_animation_frame();
        }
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
            .bg(p.canvas)
            .font_family(fonts(cx).body.clone())
            .text_size(px(text::BODY))
            .text_color(p.text)
            .child(self.search_bar())
            .child(list)
            .child(self.footer())
            .child(window_edges(window))
            .children(dialog)
            .children(self.menu.as_ref().map(|(menu, _)| menu.clone()))
    }
}
