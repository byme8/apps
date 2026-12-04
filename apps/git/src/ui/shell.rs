use std::collections::HashSet;
use std::path::PathBuf;

use gpui::{
    Axis, Context, Entity, FocusHandle, IntoElement, ListAlignment, ListState, ParentElement,
    Render, ScrollHandle, SharedString, Styled, Subscription, Window, div, prelude::*, px,
};
use ui_kit_gpui::chrome::{TitleBarState, window_edges};
use ui_kit_gpui::focus::focus_home;
use ui_kit_gpui::menu::ContextMenu;
use ui_kit_gpui::selection::Selection;
use ui_kit_gpui::split::SplitState;
use ui_kit_gpui::text_field::TextField;
use ui_kit_gpui::theme::{fonts, palette, text};
use ui_kit_gpui::{frame, inspect, snapshot};

use super::branches::{ALL_KEY, BranchRow, BranchTree};
use super::changes::Changes;
use super::chrome_state::Chrome;
use super::compare::{CompareView, FileDiffPane};
use super::details::Details;
use super::flow::FlowState;
use super::keys::{KEY_CONTEXT, Refresh};
use super::launch::Launch;
use super::log_model::LogModel;
use super::ops_ui::Ops;
use super::repo_switch::RepoSwitch;
use super::workspace::Workspace;
use crate::git::log::LogHandle;
use crate::git::refs::Refs;
use crate::git::repo::Head;
use crate::git::status::WorkStatus;
use crate::recent::{self, Recent};

pub const LIST_OVERDRAW: f32 = 200.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    Branches,
    Log,
    Files,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    Log,
    Compare,
}

pub struct Splits {
    pub outer: SplitState,
    pub center: SplitState,
    pub bottom: SplitState,
}

pub struct Shell {
    pub title: TitleBarState,
    _frame: Subscription,
    pub focus: FocusHandle,
    pub repo: Option<PathBuf>,
    pub repo_error: Option<SharedString>,
    pub head: Head,
    pub tree: BranchTree,
    pub branch_rows: Vec<BranchRow>,
    pub branch_sel: Selection<String>,
    pub collapsed: HashSet<String>,
    pub tree_pending: bool,
    pub branch_list: ListState,
    pub scope_key: String,
    pub log: LogModel,
    pub log_list: ListState,
    pub log_handle: Option<LogHandle>,
    pub log_gen: u64,
    pub details: Details,
    pub file_sel: Option<usize>,
    pub files_list: ListState,
    pub message_scroll: ScrollHandle,
    pub diff: Option<Entity<FileDiffPane>>,
    pub compare: Option<Entity<CompareView>>,
    pub compare_refs: Option<(String, String)>,
    pub view: View,
    pub pane: Pane,
    pub log_filter: Entity<TextField>,
    pub branch_filter: Entity<TextField>,
    _filters: [Subscription; 2],
    pub splits: Splits,
    pub menu: Option<(Entity<ContextMenu>, Subscription)>,
    pub opening: bool,
    pub open_gen: u64,
    pub meta_loading: bool,
    pub meta_gen: u64,
    pub launch: Launch,
    pub refs: Refs,
    pub work: WorkStatus,
    pub ops: Ops,
    pub chrome: Chrome,
    pub state_dir: Option<PathBuf>,
    pub recent: Vec<Recent>,
    pub start_sel: usize,
    pub switcher: Option<RepoSwitch>,
    pub flow: FlowState,
    pub changes: Changes,
    pub workspace: Option<Workspace>,
    _activation: Option<Subscription>,
}

fn list_state() -> ListState {
    ListState::new(0, ListAlignment::Top, px(LIST_OVERDRAW))
}

impl Shell {
    pub fn new(arg: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let log_filter = cx.new(|cx| {
            TextField::new(cx)
                .with_placeholder("Filter by message, author or hash")
                .with_label("Filter commits")
        });
        let branch_filter = cx.new(|cx| {
            TextField::new(cx)
                .with_placeholder("Filter branches")
                .with_label("Filter branches")
        });
        let filters = [
            cx.subscribe_in(&log_filter, window, Self::on_log_filter_event),
            cx.subscribe_in(&branch_filter, window, Self::on_branch_filter_event),
        ];
        let mut shell = Shell {
            title: TitleBarState::default(),
            _frame: frame::follow(window, cx),
            focus,
            repo: None,
            repo_error: None,
            head: Head::default(),
            tree: BranchTree::new(&Refs::default(), &[]),
            branch_rows: Vec::new(),
            branch_sel: Selection::default(),
            collapsed: HashSet::new(),
            tree_pending: false,
            branch_list: list_state(),
            scope_key: ALL_KEY.into(),
            log: LogModel::new(None, ""),
            log_list: list_state(),
            log_handle: None,
            log_gen: 0,
            details: Details::None,
            file_sel: None,
            files_list: list_state(),
            message_scroll: ScrollHandle::new(),
            diff: None,
            compare: None,
            compare_refs: None,
            view: View::Log,
            pane: Pane::Log,
            log_filter,
            branch_filter,
            _filters: filters,
            splits: Splits {
                outer: super::layout::outer_split(),
                center: SplitState::ratio(Axis::Vertical, 0.58, 140.0, 160.0),
                bottom: SplitState::ratio(Axis::Horizontal, 0.38, 260.0, 260.0),
            },
            menu: None,
            opening: false,
            open_gen: 0,
            meta_loading: false,
            meta_gen: 0,
            launch: Launch::default(),
            refs: Refs::default(),
            work: WorkStatus::default(),
            ops: Ops::default(),
            chrome: Chrome::default(),
            recent: Vec::new(),
            state_dir: None,
            start_sel: 0,
            switcher: None,
            flow: FlowState::default(),
            changes: Changes::new(cx),
            workspace: None,
            _activation: None,
        };
        shell._activation = Some(cx.observe_window_activation(window, |shell, window, cx| {
            if window.is_window_active() && !shell.busy() {
                shell.changes.reload = true;
                shell.load_meta(cx);
            }
        }));
        shell.set_state_dir(recent::state_dir(), cx);
        let explicit = arg.is_some();
        if let Some(path) = arg.or_else(|| std::env::current_dir().ok()) {
            shell.open_path(path, explicit, cx);
        }
        shell
    }

    pub fn ensure_panes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(repo) = self.repo.clone() else {
            return;
        };
        if self.diff.is_none() {
            self.diff = Some(cx.new(|cx| FileDiffPane::new(repo.clone(), window, cx)));
            if self.file_sel.is_some() {
                self.show_selected_file(cx);
            }
        }
        if self.compare.is_none() {
            self.compare = Some(cx.new(|cx| CompareView::new(repo, window, cx)));
        }
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        inspect::begin_frame(false, cx);
        self.ensure_panes(window, cx);
        self.apply_launch(window, cx);
        self.fit_outer(cx);
        self.chrome.forget_anchors();
        let colors = palette();
        let title = self.title_row(window, cx);
        if self.cleanup().is_some_and(|c| c.list.is_none()) {
            window.request_animation_frame();
        }
        let dialog = self.dialog_overlay(window, cx);
        let picker = self.picker_overlay(cx);
        let switcher = self.switcher_overlay(cx);
        let root = focus_home(div().id("shell"), &self.focus)
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus);
        let root = if self.repo.is_none() && self.workspace.is_none() {
            self.start_actions(root, cx)
        } else {
            self.nav_actions(root, cx)
        };
        root.on_action(cx.listener(|shell, _: &Refresh, _, cx| shell.refresh(cx)))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(colors.canvas)
            .font_family(fonts(cx).body.clone())
            .text_size(px(text::BODY))
            .text_color(colors.text)
            .child(title)
            .child(div().flex_1().min_h_0().flex().child(self.body(window, cx)))
            .child(self.status_bar(window))
            .child(window_edges(window))
            .children(picker)
            .children(switcher)
            .children(dialog)
            .children(self.menu.as_ref().map(|(menu, _)| menu.clone()))
            .child(snapshot::probe())
    }
}
