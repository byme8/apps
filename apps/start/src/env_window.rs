use gpui::{
    App, AppContext, Bounds, ClickEvent, Context, Entity, FocusHandle, IntoElement, Render,
    ScrollAnchor, ScrollHandle, SharedString, Subscription, Window, div, prelude::*, px, size,
};
use ui_kit_gpui::chrome::{
    TitleBarState, app_mark, breadcrumb, leading_inset, top_row, window_controls, window_edges,
};
use ui_kit_gpui::focus::focus_home;
use ui_kit_gpui::inspect::InspectExt;
use ui_kit_gpui::scrollbar::scrollbar;
use ui_kit_gpui::text_field::TextField;
use ui_kit_gpui::theme::{fonts, palette, space, text};
use ui_kit_gpui::widgets::{button, primary_button};

use crate::env_editor::{VarRow, var_row};
use crate::env_path::PathEdit;
use crate::env_vars::{self, Var};
use crate::keys::{ENV_CONTEXT, EnvClose, EnvSave};
use crate::settings::Shared;

const WIDTH: f32 = 960.0;
const HEIGHT: f32 = 680.0;
const MIN_WIDTH: f32 = 600.0;
const MIN_HEIGHT: f32 = 420.0;
pub const TITLE: &str = "Environment variables";
pub const PAGE_PAD: f32 = 24.0;
const FOOTER_HEIGHT: f32 = 52.0;

pub fn open(path: bool, cx: &mut App) {
    let Some(shared) = cx.try_global::<Shared>() else {
        return;
    };
    let (launcher, existing) = (shared.launcher, shared.env);
    let _ = launcher.update(cx, |_, window, _| crate::window_ctl::hide(window));
    if let Some(handle) = existing
        && handle
            .update(cx, |w, window, cx| {
                if path {
                    w.show_path(window, cx);
                }
                window.activate_window();
            })
            .is_ok()
    {
        return;
    }
    let bounds = Bounds::centered(None, size(px(WIDTH), px(HEIGHT)), cx);
    let opened = cx.open_window(
        ui_kit_gpui::chrome::window_options(TITLE, bounds, size(px(MIN_WIDTH), px(MIN_HEIGHT))),
        |window, cx| view(path, window, cx),
    );
    if let Ok(handle) = opened {
        cx.global_mut::<Shared>().env = Some(handle);
        let _ = handle.update(cx, |_, window, _| window.activate_window());
    }
    cx.activate(true);
}

pub struct Note {
    pub text: SharedString,
    pub error: bool,
}

pub struct EnvWindow {
    title: TitleBarState,
    pub focus: FocusHandle,
    pub search: Entity<TextField>,
    pub rows: Vec<VarRow>,
    pub original: Vec<Var>,
    pub system: Vec<Var>,
    pub path: Option<PathEdit>,
    pub note: Option<Note>,
    pub close_armed: bool,
    pub scroll: ScrollHandle,
    pub path_anchor: ScrollAnchor,
    _events: Vec<Subscription>,
}

pub fn view(path: bool, window: &mut Window, cx: &mut App) -> Entity<EnvWindow> {
    cx.new(|cx| EnvWindow::new(path, window, cx))
}

impl EnvWindow {
    fn new(path: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| {
            TextField::new(cx)
                .with_label("Filter variables")
                .with_placeholder("Filter by name or value")
        });
        let events = vec![
            cx.subscribe_in(&search, window, Self::on_search),
            ui_kit_gpui::frame::follow(window, cx),
        ];
        search.update(cx, |f, cx| f.focus(window, cx));
        let (user, system) = match crate::fixture::env_vars() {
            Some((user, system)) => (Ok(user), system),
            None => (env_vars::user(), env_vars::system()),
        };
        let (original, note) = match user {
            Ok(vars) => (vars, None),
            Err(e) => (
                Vec::new(),
                Some(Note {
                    text: format!("Could not read your variables: {e}").into(),
                    error: true,
                }),
            ),
        };
        let rows = original
            .iter()
            .cloned()
            .map(|v| var_row(v, window, cx))
            .collect();
        let scroll = ScrollHandle::new();
        let mut this = Self {
            path_anchor: ScrollAnchor::for_handle(scroll.clone()),
            scroll,
            title: TitleBarState::default(),
            focus: cx.focus_handle(),
            search,
            rows,
            original,
            system,
            path: None,
            note,
            close_armed: false,
            _events: events,
        };
        if path {
            this.show_path(window, cx);
        }
        this
    }

    fn footer(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let p = palette();
        let dirty = self.dirty(cx);
        let note = self.note.as_ref().map(|n| {
            let color = if n.error { p.danger_text } else { p.text_dim };
            div().text_color(color).child(n.text.clone())
        });
        let hint = (note.is_none() && dirty).then(|| {
            div()
                .text_color(p.text_dim)
                .child("Unsaved changes. Programs started after saving see them.")
        });
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(space::ITEM_X * 2.0))
            .h(px(FOOTER_HEIGHT))
            .px(px(PAGE_PAD))
            .border_t_1()
            .border_color(p.line)
            .bg(p.panel)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .children(note)
                    .children(hint),
            )
            .child(
                div()
                    .flex_none()
                    .text_size(px(text::SMALL))
                    .text_color(p.text_dim)
                    .child("Enter  Save    Esc  Close"),
            )
            .child(button("env-revert", "Revert", dirty).on_click(
                cx.listener(|w: &mut Self, _: &ClickEvent, window, cx| w.revert(window, cx)),
            ))
            .child(
                primary_button("env-save", "Save", p.accent, dirty).on_click(
                    cx.listener(|w: &mut Self, _: &ClickEvent, window, cx| w.save(window, cx)),
                ),
            )
    }
}

impl Render for EnvWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ui_kit_gpui::inspect::begin_frame(false, cx);
        let p = palette();
        let top = top_row("env-top", &self.title)
            .pl(px(leading_inset()))
            .gap(px(space::ITEM_X * 2.0))
            .child(app_mark(crate::icons::MAGNIFYING_GLASS, "Start", cx))
            .child(div().flex_1().min_w_0().child(breadcrumb(&[TITLE])))
            .child(window_controls(window, p.canvas));
        let search = div()
            .flex_none()
            .px(px(PAGE_PAD))
            .pt(px(4.0))
            .pb(px(12.0))
            .border_b_1()
            .border_color(p.line)
            .child(self.search.clone());
        let page = div()
            .id("env-page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(self.page(cx));
        let footer = self.footer(cx);
        focus_home(div().id("env"), &self.focus)
            .key_context(ENV_CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|w, _: &EnvSave, window, cx| w.save(window, cx)))
            .on_action(cx.listener(|w, _: &EnvClose, window, cx| w.request_close(window, cx)))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(p.canvas)
            .font_family(fonts(cx).body.clone())
            .text_size(px(text::BODY))
            .text_color(p.text)
            .child(top.inspect_as("title"))
            .child(search.inspect_as("filter"))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(page)
                    .child(scrollbar("env-bar", self.scroll.clone())),
            )
            .child(footer.inspect_as("footer"))
            .child(window_edges(window))
            .child(ui_kit_gpui::snapshot::probe())
    }
}
