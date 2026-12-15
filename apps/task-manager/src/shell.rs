use std::sync::Arc;
use std::time::Instant;

use gpui::{
    Context, Entity, FocusHandle, IntoElement, ListAlignment, ListState, ParentElement, Pixels,
    Render, SharedString, Styled, Subscription, Window, div, prelude::*, px,
};
use ui_kit_gpui::chrome::{TitleBarState, window_edges};
use ui_kit_gpui::focus::focus_home;
use ui_kit_gpui::frame;
use ui_kit_gpui::inspect::{self, InspectExt};
use ui_kit_gpui::menu::ContextMenu;
use ui_kit_gpui::selection;
use ui_kit_gpui::snapshot;
use ui_kit_gpui::table::TypeAhead;
use ui_kit_gpui::text_field::TextField;
use ui_kit_gpui::theme::{fonts, palette, text};

use crate::anchor::Anchor;
use crate::column_resize::ColumnView;
use crate::effects::{Boot, Effects};
use crate::end_actions::EndConfirm;
use crate::filter_field;
use crate::group_actions::ConfirmDelete;
use crate::group_dialog::GroupDialog;
use crate::keys::{self, KEY_CONTEXT};
use crate::list_sync::Shown;
use crate::model::{Model, RowKey};
use crate::perf::Perf;
use crate::sample::Sampler;
use crate::settings::{Settings, Speed, View};
use crate::theme::layout;

pub const EXIT_AFTER_FIRST_FRAME: &str = "TASK_MANAGER_EXIT_AFTER_FIRST_FRAME";

#[derive(Clone, Copy)]
pub enum Tone {
    Dim,
    Text,
    Danger,
}

pub struct Shell {
    pub(crate) title: TitleBarState,
    _frame: Subscription,
    exit_after_first_frame: bool,
    machine_requested: bool,
    pub focus: FocusHandle,
    pub model: Model,
    pub settings: Settings,
    pub resume_speed: Speed,
    pub sampler: Sampler,
    pub list: ListState,
    pub list_width: Pixels,
    pub list_generation: u64,
    pub list_rows: Vec<Shown>,
    pub columns: ColumnView,
    pub menu: Option<(Entity<ContextMenu>, Subscription)>,
    pub speed_anchor: Anchor,
    pub pending_menu: Option<(RowKey, u8)>,
    pub dialog: Option<GroupDialog>,
    pub confirm: Option<ConfirmDelete>,
    pub ending: Option<EndConfirm>,
    pub filter: Entity<TextField>,
    _filter_events: Subscription,
    pub event: Option<(SharedString, Tone)>,
    pub sample_error: Option<SharedString>,
    started: Instant,
    pub scripted_clock: Option<f64>,
    pub perf: Perf,
    pub view_changed: f64,
    pub elevated: bool,
    pub effects: Arc<dyn Effects>,
    pub restarting: bool,
    pub settings_pending: bool,
    pub network_failure_shown: bool,
    pub type_ahead: TypeAhead,
}

impl Shell {
    pub fn new(boot: Boot, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let Boot {
            elevated,
            settings,
            notice,
            sampler,
            results,
            effects,
            scripted_clock,
        } = boot;
        cx.spawn(async move |this, cx| {
            while let Ok(result) = results.recv_async().await {
                if this
                    .update(cx, |shell, cx| shell.receive(result, cx))
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let filter = cx.new(|cx| {
            TextField::new(cx)
                .with_placeholder(filter_field::PLACEHOLDER)
                .with_label("Filter")
        });
        let filter_events = cx.subscribe_in(&filter, window, Self::on_filter_event);
        let resume_speed = if settings.speed == Speed::Paused {
            Speed::Normal
        } else {
            settings.speed
        };
        Self {
            title: TitleBarState::default(),
            _frame: frame::follow(window, cx),
            exit_after_first_frame: std::env::var_os(EXIT_AFTER_FIRST_FRAME).is_some(),
            machine_requested: false,
            focus,
            model: Model::new(settings.sort, settings.groups.clone()),
            settings,
            resume_speed,
            sampler,
            list: ListState::new(0, ListAlignment::Top, px(layout::LIST_OVERDRAW)),
            list_width: px(0.),
            list_generation: 0,
            list_rows: Vec::new(),
            columns: ColumnView::default(),
            menu: None,
            speed_anchor: Anchor::default(),
            pending_menu: None,
            dialog: None,
            confirm: None,
            ending: None,
            filter,
            _filter_events: filter_events,
            event: notice.map(|n| (n.into(), Tone::Dim)),
            sample_error: None,
            started: Instant::now(),
            scripted_clock: scripted_clock.then_some(0.0),
            perf: Perf::new(),
            view_changed: f64::NEG_INFINITY,
            elevated,
            effects,
            restarting: false,
            settings_pending: false,
            network_failure_shown: false,
            type_ahead: TypeAhead::default(),
        }
    }

    pub fn clock(&self) -> f64 {
        self.scripted_clock
            .unwrap_or_else(|| self.started.elapsed().as_secs_f64())
    }

    pub fn keys_live(&self, window: &Window) -> bool {
        self.focus.is_focused(window) && !self.performance_shown()
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        inspect::begin_frame(false, cx);
        if !std::mem::replace(&mut self.machine_requested, true) {
            let sampler = self.sampler.clone();
            window.on_next_frame(move |_, _| sampler.open_machine());
        }
        if std::mem::take(&mut self.exit_after_first_frame) {
            window.on_next_frame(|_, cx| cx.quit());
        }
        let colors = palette();
        let content = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .child(self.content_top(window, cx).inspect_as("title bar"))
            .child(self.view_body(window, cx));
        let body = div()
            .flex()
            .flex_1()
            .min_h_0()
            .child(self.sidebar(cx).inspect_as("sidebar"))
            .child(content);
        let dialog = self
            .group_dialog(window, cx)
            .map(|d| d.inspect_as("group dialog"));
        let confirm = self
            .delete_dialog(window, cx)
            .map(|d| d.inspect_as("delete dialog"));
        let ending = self
            .end_dialog(window, cx)
            .map(|d| d.inspect_as("end dialog"));
        focus_home(div().id("shell"), &self.focus)
            .key_context(format!("{KEY_CONTEXT} {}", selection::KEY_CONTEXT).as_str())
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::on_up))
            .on_action(cx.listener(Self::on_down))
            .on_action(cx.listener(Self::on_extend_up))
            .on_action(cx.listener(Self::on_extend_down))
            .on_action(cx.listener(Self::on_extend_home))
            .on_action(cx.listener(Self::on_extend_end))
            .on_action(cx.listener(Self::on_select_all))
            .on_action(cx.listener(Self::on_toggle_focused))
            .on_action(cx.listener(Self::on_home))
            .on_action(cx.listener(Self::on_end))
            .on_action(cx.listener(Self::on_page_up))
            .on_action(cx.listener(Self::on_page_down))
            .on_action(cx.listener(Self::on_expand))
            .on_action(cx.listener(Self::on_collapse))
            .on_action(cx.listener(Self::on_next_sort))
            .on_action(cx.listener(Self::on_toggle_pause))
            .on_action(cx.listener(Self::on_refresh))
            .on_action(cx.listener(Self::on_new_group))
            .on_action(cx.listener(Self::on_edit_group))
            .on_action(cx.listener(Self::on_delete_group))
            .on_action(cx.listener(Self::on_move_up))
            .on_action(cx.listener(Self::on_move_down))
            .on_action(cx.listener(Self::on_open_menu))
            .on_action(cx.listener(Self::on_end_task))
            .on_action(cx.listener(Self::on_end_tree))
            .on_action(cx.listener(Self::on_open_location))
            .on_action(cx.listener(Self::on_focus_filter))
            .on_action(cx.listener(Self::on_clear_filter))
            .on_key_down(cx.listener(Self::on_type_ahead))
            .on_action(cx.listener(|shell, _: &keys::ShowProcesses, window, cx| {
                shell.show_view(View::Processes, window, cx)
            }))
            .on_action(cx.listener(|shell, _: &keys::ShowPerformance, window, cx| {
                shell.show_view(View::Performance, window, cx)
            }))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(colors.canvas)
            .font_family(fonts(cx).body.clone())
            .text_size(px(text::BODY))
            .text_color(colors.text)
            .child(body)
            .child(self.status_bar().inspect_as("status bar"))
            .child(window_edges(window))
            .children(dialog)
            .children(confirm)
            .children(ending)
            .children(self.menu.as_ref().map(|(menu, _)| menu.clone()))
            .child(snapshot::probe())
    }
}
